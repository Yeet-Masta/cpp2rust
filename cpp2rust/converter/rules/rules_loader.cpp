// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/rules/rules_loader.h"

#include <clang/AST/ASTContext.h>
#include <clang/Basic/LangOptions.h>
#include <clang/Lex/Lexer.h>
#include <clang/Lex/Preprocessor.h>
#include <clang/Sema/EnterExpressionEvaluationContext.h>
#include <clang/Sema/Lookup.h>
#include <clang/Sema/Sema.h>
#include <clang/Sema/TemplateDeduction.h>
#include <llvm/ADT/DenseSet.h>
#include <llvm/ADT/STLExtras.h>
#include <llvm/ADT/StringExtras.h>
#include <llvm/ADT/StringMap.h>
#include <llvm/ADT/StringSet.h>
#include <llvm/ADT/StringSwitch.h>
#include <llvm/Support/Error.h>
#include <llvm/Support/ErrorHandling.h>
#include <llvm/Support/JSON.h>
#include <llvm/Support/MemoryBuffer.h>

#include <cassert>
#include <filesystem>
#include <format>
#include <optional>
#include <ranges>
#include <set>
#include <string>
#include <unordered_set>
#include <variant>
#include <vector>

#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/exception_specifications.h"
#include "converter/exceptions.h"
#include "converter/function_aliases.h"
#include "converter/library_uses.h"
#include "converter/mapper.h"
#include "converter/program_visitor.h"
#include "converter/rules/decls.h"
#include "converter/rules/registry.h"
#include "converter/rules/rule_keys.h"
#include "converter/stream_library.h"
#include "logging.h"

namespace cpp2rust::RulesLoader {

namespace {

using RuleUse = std::variant<const clang::Expr *, clang::QualType>;

bool IsDefaultInit(const clang::Expr *expr) {
  if (auto *list = llvm::dyn_cast<clang::InitListExpr>(expr)) {
    auto *syntactic = list->isSyntacticForm() ? list : list->getSyntacticForm();
    return syntactic->getNumInits() == 0;
  }
  if (auto *construct = llvm::dyn_cast<clang::CXXConstructExpr>(expr)) {
    return construct->getConstructor()->isDefaultConstructor();
  }
  return llvm::isa<clang::ImplicitValueInitExpr, clang::CXXScalarValueInitExpr>(
      expr);
}

class RuleUsageCollector : public ProgramVisitor<RuleUsageCollector> {
public:
  RuleUsageCollector(clang::Sema &sema, std::unordered_set<std::string> &keys,
                     std::vector<RuleUse> &uses)
      : ctx_(sema.Context), sema_(sema), keys_(keys), uses_(uses) {}

  // The translation of an expression may need others than those in it.
  void AddBuiltinTypes() {
    for (clang::QualType type :
         {ctx_.VoidTy, ctx_.BoolTy, ctx_.CharTy, ctx_.SignedCharTy,
          ctx_.UnsignedCharTy, ctx_.ShortTy, ctx_.UnsignedShortTy, ctx_.IntTy,
          ctx_.UnsignedIntTy, ctx_.LongTy, ctx_.UnsignedLongTy, ctx_.LongLongTy,
          ctx_.UnsignedLongLongTy, ctx_.FloatTy, ctx_.DoubleTy}) {
      AddType(type);
    }
  }

  bool shouldVisitImplicitCode() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (decl &&
        !llvm::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(decl) &&
        !decl->getParentFunctionOrMethod() &&
        ctx_.getSourceManager().isInSystemHeader(DefinitionLocation(decl))) {
      return true;
    }
    if (auto *function = llvm::dyn_cast_or_null<clang::FunctionDecl>(decl);
        function && function->isDeleted()) {
      return true;
    }
    if (!ForEachHiddenSpecialization(
            decl, [&](clang::Decl *spec) { return TraverseDecl(spec); })) {
      return false;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  // As that of the base class, which iterates over a set that changes when the
  // functions that are defined meanwhile instantiate the template again.
  template <typename Template>
  bool TraverseTemplateInstantiations(Template *decl) {
    llvm::DenseSet<const clang::Decl *> visited;
    for (bool found = true; found;) {
      found = false;
      auto specs = decl->specializations();
      llvm::SmallVector<clang::Decl *> found_specs(specs.begin(), specs.end());
      for (auto *spec : found_specs) {
        if (!visited.insert(spec).second) {
          continue;
        }
        found = true;
        for (auto *redecl : spec->redecls()) {
          if (IsImplicitInstantiation(redecl) && !TraverseDecl(redecl)) {
            return false;
          }
        }
      }
    }
    return true;
  }

  static bool IsImplicitInstantiation(const clang::Decl *decl) {
    if (auto *spec =
            llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
      return !spec->isExplicitInstantiationOrSpecialization();
    }
    if (auto *spec =
            llvm::dyn_cast<clang::VarTemplateSpecializationDecl>(decl)) {
      return !spec->isExplicitInstantiationOrSpecialization();
    }
    // The explicit instantiations of a function have no other place.
    auto *function = llvm::dyn_cast<clang::FunctionDecl>(decl);
    return function && function->getTemplateSpecializationKind() !=
                           clang::TSK_ExplicitSpecialization;
  }

  static clang::SourceLocation DefinitionLocation(const clang::Decl *decl) {
    if (auto *spec =
            llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl);
        spec && spec->isExplicitInstantiationOrSpecialization() &&
        !spec->isExplicitSpecialization()) {
      return spec->getSpecializedTemplate()->getLocation();
    }
    return decl->getLocation();
  }

  bool VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
    if (auto *spec =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl);
        spec && IsLibraryOnlySpecialization(spec)) {
      return true;
    }
    if (decl->isThisDeclarationADefinition()) {
      DefineMembers(decl);
    }
    return true;
  }

  bool VisitExpr(clang::Expr *expr) {
    if (expr->getType().isNull() || expr->isTypeDependent() ||
        expr->isValueDependent()) {
      return true;
    }
    // An enumerator of the program may have the name of a function.
    if (auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(expr);
        ref && llvm::isa<clang::EnumConstantDecl>(ref->getDecl()) &&
        !ctx_.getSourceManager().isInSystemHeader(
            ref->getDecl()->getLocation())) {
      AddType(expr->getType());
      return true;
    }
    AddKey(ExprKey(ctx_, expr));
    AddType(expr->getType());
    uses_.push_back(expr);
    return true;
  }

  bool VisitValueDecl(clang::ValueDecl *decl) {
    AddType(decl->getType());
    return true;
  }

  // The type of the number that it is replaced by.
  bool VisitAddrLabelExpr(clang::AddrLabelExpr *) {
    AddType(ctx_.getUIntPtrType());
    return true;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    AddReferencedDecl(expr->getDecl());
    return true;
  }

  // The allocation functions of the library, which are called if the program
  // replaces some of them.
  bool VisitCXXNewExpr(clang::CXXNewExpr *expr) {
    AddAllocationFunction(expr->getOperatorNew());
    AddAllocationFunction(expr->getOperatorDelete());
    return true;
  }

  bool VisitCXXDeleteExpr(clang::CXXDeleteExpr *expr) {
    AddAllocationFunction(expr->getOperatorDelete());
    return true;
  }

  // See CheckExceptionSpecifications.
  bool VisitFunctionDecl(clang::FunctionDecl *decl) {
    if (HasCheckedSpecification(decl)) {
      AddKey("std/unexpected");
      AddKey("std/terminate");
    }
    return true;
  }

  bool VisitCXXDestructorDecl(clang::CXXDestructorDecl *decl) {
    AddAllocationFunction(decl->getOperatorDelete());
    return true;
  }

  void AddAllocationFunction(const clang::FunctionDecl *function) {
    if (!function || !function->isReplaceableGlobalAllocationFunction()) {
      return;
    }
    // Those of arrays and those with other parameters call the others.
    for (auto op : {clang::OO_New, clang::OO_Delete}) {
      auto name = ctx_.DeclarationNames.getCXXOperatorName(op);
      for (auto *decl : ctx_.getTranslationUnitDecl()->lookup(name)) {
        if (auto *declared = llvm::dyn_cast<clang::FunctionDecl>(decl)) {
          AddKey(FunctionKey(declared));
        }
      }
    }
  }

  bool VisitMemberExpr(clang::MemberExpr *expr) {
    AddReferencedDecl(expr->getMemberDecl());
    AddObjectMemberKey(expr->getBase(), expr->getMemberDecl());
    return true;
  }

  bool VisitCXXOperatorCallExpr(clang::CXXOperatorCallExpr *expr) {
    if (auto method = llvm::dyn_cast_or_null<clang::CXXMethodDecl>(
            expr->getDirectCallee());
        method && expr->getNumArgs() > 0) {
      AddObjectMemberKey(expr->getArg(0), method);
    }
    return true;
  }

  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    AddReferencedDecl(expr->getConstructor());
    return true;
  }

  bool VisitEnumDecl(clang::EnumDecl *decl) {
    if (decl->getIntegerType().isNull()) {
      return true;
    }
    AddType(decl->getIntegerType());
    AddType(decl->getPromotionType());
    return true;
  }

  bool VisitTypedefNameDecl(clang::TypedefNameDecl *decl) {
    AddType(decl->getUnderlyingType());
    return true;
  }

  bool VisitTypeLoc(clang::TypeLoc loc) {
    AddType(loc.getType());
    return true;
  }

private:
  // Defines the implicit members of a class after those of the classes of its
  // elements and fields, so that one that can't be defined is found in the
  // class that it belongs to, not in the first one that uses it.
  void DefineMembers(clang::CXXRecordDecl *decl) {
    decl = decl ? decl->getDefinition() : nullptr;
    if (!decl || decl->isDependentType() || !defined_.insert(decl).second) {
      return;
    }
    if (auto *spec =
            llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
      for (const auto &arg : spec->getTemplateArgs().asArray()) {
        if (arg.getKind() == clang::TemplateArgument::Type) {
          DefineMembers(arg.getAsType());
        }
      }
    }
    for (const auto *field : decl->fields()) {
      DefineMembers(field->getType());
    }
    if (!ctx_.getSourceManager().isInSystemHeader(DefinitionLocation(decl)) &&
        IsConvertibleCXXRecordDecl(decl) &&
        (decl->isStruct() || decl->isClass())) {
      DefineImplicitMembers(sema_, decl);
    }
  }

  void DefineMembers(clang::QualType type) {
    DefineMembers(type->getBaseElementTypeUnsafe()->getAsCXXRecordDecl());
  }

  void AddKey(const std::string &key) {
    if (!key.empty()) {
      keys_.insert(key);
    }
  }

  // The class of the object may inherit the member from an internal one.
  void AddObjectMemberKey(const clang::Expr *object,
                          const clang::ValueDecl *member) {
    for (auto *record : RuleKeys::GetClassesOfObject(object)) {
      if (!record->isDependentType() &&
          ctx_.getSourceManager().isInSystemHeader(record->getLocation())) {
        AddKey(MemberKey(ClassKey(record), MemberName(member->getDeclName())));
      }
    }
  }

  void AddReferencedDecl(const clang::ValueDecl *decl) {
    AddType(decl->getType());
    if (const auto *fn = llvm::dyn_cast<clang::FunctionDecl>(decl)) {
      if (fn->isReservedGlobalPlacementOperator()) {
        // See RequiredClasses.
        AddKey("std/nothrow_t");
      }
      for (const auto *redecl : fn->redecls()) {
        AddType(redecl->getReturnType());
        for (const auto *param : redecl->parameters()) {
          AddType(param->getType());
        }
      }
    }
  }

  void AddType(clang::QualType type) {
    if (type.isNull() || type->isDependentType() ||
        !seen_.insert(type.getAsOpaquePtr()).second) {
      return;
    }
    AddKey(TypeKey(type));
    if (const auto *alias =
            llvm::dyn_cast<clang::TypedefType>(type.getTypePtr())) {
      AddKey(DeclKey(alias->getDecl()));
      if (const auto *record = llvm::dyn_cast<clang::RecordDecl>(
              alias->getDecl()->getDeclContext())) {
        AddKey(ClassKey(record));
      }
    }
    if (auto desugared = type.getSingleStepDesugaredType(ctx_);
        desugared != type) {
      if (const auto *spec = llvm::dyn_cast<clang::TemplateSpecializationType>(
              type.getTypePtr())) {
        AddTemplateArgs(spec->template_arguments());
      }
      return AddType(desugared);
    }
    if (type->isNullPtrType()) {
      if (!ctx_.getLangOpts().CPlusPlus) {
        return AddType(ctx_.VoidPtrTy);
      }
      return AddKey("std/nullptr_t");
    }
    if (type->isBuiltinType() || type->isUndeducedType()) {
      return;
    }
    if (type->isPointerType() || type->isReferenceType()) {
      return AddType(type->getPointeeType());
    }
    if (const auto *member = type->getAs<clang::MemberPointerType>()) {
      AddType(ctx_.getCanonicalTagType(member->getMostRecentCXXRecordDecl()));
      return AddType(member->getPointeeType());
    }
    if (const auto *array = ctx_.getAsArrayType(type)) {
      return AddType(array->getElementType());
    }
    if (const auto *atomic = type->getAs<clang::AtomicType>()) {
      return AddType(atomic->getValueType());
    }
    if (const auto *complex = type->getAs<clang::ComplexType>()) {
      return AddType(complex->getElementType());
    }
    if (type->isBitIntType()) {
      return;
    }
    if (const auto *vector = type->getAs<clang::VectorType>()) {
      return AddType(vector->getElementType());
    }
    if (const auto *fn = type->getAs<clang::FunctionType>()) {
      AddType(fn->getReturnType());
      if (const auto *proto = llvm::dyn_cast<clang::FunctionProtoType>(fn)) {
        for (auto param : proto->param_types()) {
          AddType(param);
        }
      }
      return;
    }
    if (const auto *enum_decl = type->getAsEnumDecl()) {
      return AddType(enum_decl->getIntegerType());
    }
    if (type->isRecordType()) {
      if (auto *record = type->getAsCXXRecordDecl()) {
        if (const auto *spec =
                llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(
                    record)) {
          AddTemplateArgs(spec->getTemplateArgs().asArray());
        }
        if (ctx_.getSourceManager().isInSystemHeader(record->getLocation())) {
          AddSpecialMembers(record);
        }
        if (record->hasDefinition()) {
          uses_.push_back(type);
        }
        AddIterator(type, record);
      }
      AddForeignFields(type->getAsRecordDecl()->getDefinition());
      return;
    }
    type.dump();
    assert(0 && "type is not scanned");
  }

  // A struct of C that has no rule is translated with its fields.
  void AddForeignFields(const clang::RecordDecl *record) {
    if (!record ||
        !ctx_.getSourceManager().isInSystemHeader(record->getLocation())) {
      return;
    }
    const clang::DeclContext *context = record;
    while (context->isRecord()) {
      context = context->getParent()->getRedeclContext();
    }
    if (context->isTranslationUnit()) {
      for (const auto *field : record->fields()) {
        AddType(field->getType());
      }
    }
  }

  void AddSpecialMembers(clang::CXXRecordDecl *record) {
    if (!record->hasDefinition()) {
      return;
    }
    sema_.ForceDeclarationOfImplicitMembers(record->getDefinition());
    for (const auto *method : record->getDefinition()->methods()) {
      if (llvm::isa<clang::CXXConstructorDecl>(method) ||
          llvm::isa<clang::CXXDestructorDecl>(method) ||
          method->isCopyAssignmentOperator() ||
          method->isMoveAssignmentOperator()) {
        AddKey(FunctionKey(method));
      }
    }
  }

  void AddIterator(clang::QualType type, const clang::CXXRecordDecl *record) {
    // Builtin records (e.g., __va_list_tag) are not iterators and have no
    // location to instantiate std::iterator_traits at.
    if (record->isImplicit()) {
      return;
    }
    auto *traits =
        RuleDecls::IteratorTraits(sema_, type, record->getLocation());
    if (!traits) {
      return;
    }
    AddKey(kAnyIteratorKey);
    for (auto name : RuleDecls::kIteratorTraitsMembers) {
      AddType(RuleDecls::IteratorTraitsMember(sema_, traits, name));
    }
  }

  void AddTemplateArgs(llvm::ArrayRef<clang::TemplateArgument> args) {
    for (const auto &arg : args) {
      switch (arg.getKind()) {
      case clang::TemplateArgument::Type:
        AddType(arg.getAsType());
        break;
      case clang::TemplateArgument::Pack:
        AddTemplateArgs(arg.pack_elements());
        break;
      case clang::TemplateArgument::Null:
      case clang::TemplateArgument::Integral:
      case clang::TemplateArgument::NullPtr:
      case clang::TemplateArgument::Declaration:
      case clang::TemplateArgument::StructuralValue:
      case clang::TemplateArgument::Expression:
      case clang::TemplateArgument::Template:
        break;
      default:
        assert(0 && "template argument kind is not scanned");
        break;
      }
    }
  }

  clang::ASTContext &ctx_;
  clang::Sema &sema_;
  std::unordered_set<std::string> &keys_;
  std::vector<RuleUse> &uses_;
  llvm::DenseSet<const clang::CXXRecordDecl *> defined_;
  llvm::DenseSet<const void *> seen_;
};

const llvm::json::Object &CIndex() {
  static const llvm::json::Object index =
      ReadIndex(std::filesystem::path(RULES_INDEX_DIR) / "c.json");
  return index;
}

const llvm::json::Object &CxxIndex() {
  static const llvm::json::Object index =
      ReadIndex(std::filesystem::path(RULES_INDEX_DIR) / "cpp.json");
  return index;
}

// Declares the operators in a namespace of rules or library functions, whose
// code would otherwise use the global ones of the program. Those aren't visible
// to the code of the standard library.
std::string HideGlobalOperators(std::string_view ns,
                                const clang::LangOptions &opts) {
  // A conversion operator template of the program may check its properties, and
  // so it is defined, but only the first time that the namespace is opened.
  auto out = std::format("#ifndef __{0}_hidden\n"
                         "#define __{0}_hidden\n"
                         "class cpp2rust_hidden {{ cpp2rust_hidden(); "
                         "cpp2rust_hidden(const cpp2rust_hidden &); }};\n"
                         "#endif\n",
                         ns);
  auto declare = [&](std::string_view op, std::string_view params) {
    out += std::format("void operator{}({});\n", op, params);
  };
  for (auto *op : {"+",  "-",  "*",  "/",   "%",   "^",  "&",  "|",
                   "==", "!=", "<",  ">",   "<=",  ">=", "<<", ">>",
                   "+=", "-=", "*=", "/=",  "%=",  "^=", "&=", "|=",
                   "&&", "||", ",",  "<<=", ">>=", "->*"}) {
    declare(op, "const cpp2rust_hidden &, const cpp2rust_hidden &");
  }
  if (opts.CPlusPlus20) {
    declare("<=>", "const cpp2rust_hidden &, const cpp2rust_hidden &");
  }
  for (auto *op : {"~", "!", "++", "--"}) {
    declare(op, "const cpp2rust_hidden &");
  }
  return out;
}

std::string WrapRule(const llvm::json::Object &rule, bool is_cxx) {
  auto dir = rule.getString("dir")->str();
  auto text = rule.getString("text")->str();
  if (!is_cxx) {
    return std::format("#define {0} cpp2rust_rules_{1}_{0}\n{2}#undef {0}\n",
                       rule.getString("name")->str(), dir, text);
  }
  return std::format(
      "namespace cpp2rust_rules {{\nnamespace cpp2rust_rules_{} {{\n{}}}\n}}\n",
      dir, text);
}

unsigned CxxStandard(const clang::LangOptions &opts) {
  if (opts.CPlusPlus26) {
    return 26;
  }
  if (opts.CPlusPlus23) {
    return 23;
  }
  if (opts.CPlusPlus20) {
    return 20;
  }
  if (opts.CPlusPlus17) {
    return 17;
  }
  if (opts.CPlusPlus14) {
    return 14;
  }
  return 11;
}

bool IsInStandard(const llvm::json::Object &entry, unsigned standard) {
  if (auto since = entry.getInteger("since"); since && *since > standard) {
    return false;
  }
  if (auto until = entry.getInteger("until"); until && *until <= standard) {
    return false;
  }
  return true;
}

class RequirementsLoader {
public:
  RequirementsLoader(const llvm::json::Object &requirements, unsigned standard,
                     std::unordered_set<std::string> &loaded)
      : requirements_(requirements), standard_(standard), loaded_(loaded) {}

  void Load(const std::string &trait) {
    if (!loaded_.insert(trait).second) {
      return;
    }
    auto entries = requirements_.getArray(trait);
    if (!entries) {
      return;
    }
    for (const auto &value : *entries) {
      const auto &entry = *value.getAsObject();
      if (!IsInStandard(entry, standard_)) {
        continue;
      }
      for (const auto &use : *entry.getArray("uses")) {
        Load(use.getAsString()->str());
      }
      text_ += "namespace " + entry.getString("namespace")->str() + " {\n" +
               entry.getString("text")->str() + "}\n";
      names_.push_back(trait);
    }
  }

  const std::string &Text() const { return text_; }

  const std::vector<std::string> &Names() const { return names_; }

private:
  const llvm::json::Object &requirements_;
  unsigned standard_;
  std::unordered_set<std::string> &loaded_;
  std::string text_;
  std::vector<std::string> names_;
};

std::string
BuildRulesEpilogue(const std::unordered_set<std::string> &keys,
                   const clang::LangOptions &opts, Model model,
                   std::unordered_set<std::string> &loaded_rules,
                   std::unordered_set<std::string> &loaded_requirements) {
  bool is_cxx = opts.CPlusPlus;
  const auto &index = is_cxx ? CxxIndex() : CIndex();
  unsigned standard = is_cxx ? CxxStandard(opts) : 0;
  auto common = index.getString("common");
  std::string includes;
  std::string out;
  if (loaded_rules.insert("common").second) {
    if (is_cxx) {
      includes += "#include <type_traits>\n#include <utility>\n";
      if (standard >= 20) {
        includes += "#include <compare>\n";
      }
    }
    if (is_cxx) {
      out += "namespace cpp2rust_rules {\n" +
             HideGlobalOperators("cpp2rust_rules", opts) + "}\n";
    }
    if (!common->empty()) {
      out += "namespace cpp2rust_rules {\n" + common->str() + "}\n";
    }
  }
  auto rules = index.getObject("rules");
  RequirementsLoader requirements(*index.getObject("requirements"), standard,
                                  loaded_requirements);
  std::vector<std::string> candidates(keys.begin(), keys.end());
  candidates.push_back(kAnyClassKey);
  for (const auto &key : candidates) {
    auto entries = rules->getArray(key);
    if (!entries) {
      continue;
    }
    for (const auto &entry : *entries) {
      auto rule = entry.getAsObject();
      // -fchar8_t adds the type to older standards.
      bool is_char8 = opts.Char8 && key.find("char8_t") != std::string::npos;
      if (!IsInStandard(*rule, is_char8 ? std::max(standard, 20u) : standard)) {
        continue;
      }
      if (auto required = rule->getArray("requires");
          required &&
          !llvm::all_of(*required, [&](const llvm::json::Value &key) {
            return keys.contains(key.getAsString()->str());
          })) {
        continue;
      }
      auto dir = rule->getString("dir")->str();
      auto name = rule->getString("name")->str();
      if (UsesStreamLibrary() && HasStreamRules(dir)) {
        continue;
      }
      if (!loaded_rules.insert(dir + '/' + name).second) {
        continue;
      }
      out += WrapRule(*rule, is_cxx);
      if (is_cxx) {
        log() << "bounds of " << dir << '/' << name << ':';
        for (const auto &trait :
             RuleRegistry::GetBoundTraits(model, dir, name)) {
          log() << ' ' << trait;
          requirements.Load(trait);
        }
        log() << '\n';
      }
    }
  }
  log() << "requirements loaded, c++" << standard << ':';
  for (const auto &name : requirements.Names()) {
    log() << ' ' << name;
  }
  log() << '\n';
  return includes + requirements.Text() + out;
}

class RequirementInstantiator {
public:
  RequirementInstantiator(
      clang::Sema &sema, std::set<std::vector<const void *>> &instantiated,
      std::vector<const clang::FunctionDecl *> &instantiations,
      std::vector<RuleRegistry::RequirementImpl> &impls,
      std::set<const void *> &iterator_references)
      : sema_(sema), ctx_(sema.Context), instantiated_(instantiated),
        instantiations_(instantiations), impls_(impls),
        iterator_references_(iterator_references) {}

  void Instantiate(const clang::Expr *expr) {
    if (auto type = ctx_.getBaseElementType(expr->getType());
        type->isRecordType() && IsDefaultInit(expr)) {
      InstantiateTypeBounds(type, /*default_value=*/true);
    }
    if (!llvm::isa<clang::CallExpr, clang::CXXConstructExpr,
                   clang::CXXRewrittenBinaryOperator>(expr)) {
      return;
    }
    if (auto *call = llvm::dyn_cast<clang::CallExpr>(expr)) {
      if (auto *callee = call->getDirectCallee()) {
        auto *enclosing = RuleRegistry::GetEnclosingRequirement(callee);
        if (!enclosing) {
          enclosing = RuleRegistry::GetEnclosingConcept(callee);
        }
        if (enclosing) {
          auto types = RuleRegistry::GetRequirementTypes(callee);
          // The names that the requirement gives to them, as in std::ptrdiff_t.
          if (auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(
                  call->getCallee()->IgnoreParenImpCasts())) {
            for (size_t i = 0;
                 i < types.size() && i < ref->getNumTemplateArgs(); ++i) {
              const auto &arg = ref->getTemplateArgs()[i].getArgument();
              if (arg.getKind() == clang::TemplateArgument::Type &&
                  ctx_.hasSameType(arg.getAsType(), types[i])) {
                types[i] = arg.getAsType();
              }
            }
          }
          // A forwarded argument is an rvalue if its type isn't a reference, as
          // for the packs of rules.
          auto *params = callee->getPrimaryTemplate()->getTemplateParameters();
          for (size_t i = params->hasParameterPack() ? params->size() - 1
                                                     : types.size();
               i < types.size(); ++i) {
            if (!types[i]->isLValueReferenceType()) {
              types[i] = ctx_.getRValueReferenceType(types[i]);
            }
          }
          types.front() =
              types.front().getNonReferenceType().getUnqualifiedType();
          InstantiateTrait(enclosing->getName(), types);
          return;
        }
      }
    }
    InstantiateBounds(expr);
  }

  void Instantiate(clang::QualType type) {
    InstantiateTypeBounds(type, /*default_value=*/false);
  }

  // Called once all uses are instantiated.
  void Finish() {
    for (auto &impl : impls_) {
      impl.from_iterator |=
          llvm::any_of(llvm::ArrayRef(impl.types).drop_front(), [&](auto type) {
            return iterator_references_.contains(
                type.getCanonicalType().getAsOpaquePtr());
          });
    }
  }

private:
  // std::array<T, N> and std::pair<T, U> are valid for a T that is not
  // DefaultConstructible, as long as no default value is built.
  void InstantiateTypeBounds(clang::QualType type, bool default_value) {
    auto [rule, bindings] = RuleRegistry::Search(ctx_, type);
    if (llvm::any_of(bindings, [&](const auto &arg) {
          return arg.getKind() == clang::TemplateArgument::Type &&
                 !sema_.isCompleteType(
                     type->getAsCXXRecordDecl()->getLocation(),
                     arg.getAsType());
        })) {
      return;
    }
    InstantiateBounds(type, default_value);
  }

  template <typename Use>
  void InstantiateBounds(Use use, bool default_value = true) {
    auto [rule, bindings] = RuleRegistry::Search(ctx_, use);
    if (!rule) {
      return;
    }
    use_ = use;
    for (const auto &bound : rule->bounds) {
      if (!default_value && bound.trait_name == "DefaultConstructible") {
        continue;
      }
      if (!RuleRegistry::GetRequirement(ctx_, bound.trait_name) &&
          !RuleRegistry::GetConcept(ctx_, bound.trait_name)) {
        continue;
      }
      if (bound.self.kind != TranslationRule::BoundArg::Kind::kGeneric &&
          !(HasType(bound.self) && llvm::all_of(bound.types, HasType))) {
        continue;
      }
      std::vector<clang::QualType> types{Type(bound.self)};
      for (const auto &arg : bound.types) {
        AppendTypes(arg, bindings, types);
      }
      bool forwards = llvm::any_of(
          bound.types, [&](const auto &arg) { return IsPack(arg, bindings); });
      InstantiateTrait(bound.trait_name, types,
                       forwards ? std::get<const clang::Expr *>(use_)
                                : nullptr);
    }
  }

  void InstantiateTrait(llvm::StringRef trait,
                        llvm::ArrayRef<clang::QualType> types,
                        const clang::Expr *call = nullptr) {
    if (auto *requirement = RuleRegistry::GetRequirement(ctx_, trait)) {
      AddImpl(InstantiateAll(requirement, types), call);
    }
    if (auto *concept_ns = RuleRegistry::GetConcept(ctx_, trait)) {
      InstantiateAll(concept_ns, types);
    }
  }

  RuleRegistry::RequirementImpl
  InstantiateAll(clang::NamespaceDecl *requirement,
                 llvm::ArrayRef<clang::QualType> types) {
    RuleRegistry::RequirementImpl impl{requirement, nullptr, types.vec(), {}};
    if (!instantiated_.insert(Key(requirement, types)).second) {
      return impl;
    }
    auto *clauses = RuleRegistry::GetOptionalClauses(requirement);
    for (auto *decl : requirement->decls()) {
      if (auto *tmpl = llvm::dyn_cast<clang::FunctionTemplateDecl>(decl)) {
        impl.methods.push_back(InstantiateFunction(requirement->getName(), tmpl,
                                                   types, /*required=*/true));
      } else if (auto *alias =
                     llvm::dyn_cast<clang::TypeAliasTemplateDecl>(decl)) {
        impl.params = alias->getTemplateParameters();
      } else if (auto *optional = llvm::dyn_cast<clang::NamespaceDecl>(decl)) {
        for (auto *nested : optional->decls()) {
          auto *tmpl = llvm::dyn_cast<clang::FunctionTemplateDecl>(nested);
          if (!tmpl) {
            continue;
          }
          auto *function = InstantiateFunction(requirement->getName(), tmpl,
                                               types, /*required=*/false);
          if (optional == clauses) {
            continue;
          }
          impl.params = tmpl->getTemplateParameters();
          if (function) {
            impl.methods.push_back(function);
          }
        }
      }
    }
    if (!impl.methods.empty()) {
      auto *method = impl.methods.front();
      impl.params = method->getPrimaryTemplate()->getTemplateParameters();
      impl.types = RuleRegistry::GetRequirementTypes(method);
      for (size_t i = 0; i < types.size() && i < impl.types.size(); ++i) {
        if (ctx_.hasSameType(types[i], impl.types[i])) {
          impl.types[i] = types[i];
        }
      }
      // The parameters are written with the same names.
      for (const auto *function : impl.methods) {
        for (auto *param : function->parameters()) {
          auto it = llvm::find_if(impl.types, [&](auto type) {
            return ctx_.hasSameType(type, param->getType());
          });
          if (it != impl.types.end()) {
            const_cast<clang::ParmVarDecl *>(param)->setType(*it);
          }
        }
      }
    }
    return impl;
  }

  void AddImpl(RuleRegistry::RequirementImpl impl, const clang::Expr *call) {
    auto key = Key(impl.trait, impl.types);
    auto it = llvm::find_if(impls_, [&](const auto &other) {
      return Key(other.trait, other.types) == key;
    });
    if (it == impls_.end() && impl.params) {
      it = impls_.insert(it, std::move(impl));
    }
    if (it != impls_.end() && call) {
      it->calls.push_back(call);
    }
  }

  static std::vector<const void *> Key(const clang::NamespaceDecl *requirement,
                                       llvm::ArrayRef<clang::QualType> types) {
    std::vector<const void *> key{requirement};
    for (auto type : types) {
      key.push_back(type.getCanonicalType().getAsOpaquePtr());
    }
    return key;
  }

  // The generics of Rust have no const, as in std::pair<const Key, T>.
  clang::QualType GenericType(unsigned n) {
    auto type = std::visit(
        [&](auto use) { return RuleRegistry::GetGenericType(ctx_, use, n); },
        use_);
    return type->isRecordType() && type.isConstQualified()
               ? type.getUnqualifiedType()
               : type;
  }

  static bool IsPack(const TranslationRule::BoundArg &arg,
                     const Matcher::Bindings &bindings) {
    return arg.kind == TranslationRule::BoundArg::Kind::kGeneric &&
           arg.generic <= bindings.size() &&
           bindings[arg.generic - 1].getKind() == clang::TemplateArgument::Pack;
  }

  static bool HasType(const TranslationRule::BoundArg &arg) {
    using Kind = TranslationRule::BoundArg::Kind;
    switch (arg.kind) {
    case Kind::kGeneric:
    case Kind::kAssoc:
      return true;
    case Kind::kTuple:
    case Kind::kProjection:
      return llvm::all_of(arg.args, HasType);
    case Kind::kPath:
      return arg.name == "OrphanRuleMarker" ||
             (arg.args.size() == 1 &&
              (arg.name == "LvalueRef" || arg.name == "RvalueRef" ||
               arg.name == "Const") &&
              HasType(arg.args[0]));
    case Kind::kOther:
      return false;
    }
    assert(0 && "a bound argument has a kind");
    return false;
  }

  void AppendTypes(const TranslationRule::BoundArg &arg,
                   const Matcher::Bindings &bindings,
                   std::vector<clang::QualType> &types) {
    if (arg.kind == TranslationRule::BoundArg::Kind::kAssoc ||
        (arg.kind == TranslationRule::BoundArg::Kind::kPath &&
         arg.name == "OrphanRuleMarker")) {
      return;
    }
    if (IsPack(arg, bindings)) {
      for (const auto &elem : bindings[arg.generic - 1].pack_elements()) {
        auto type = elem.getAsType();
        if (!type->isLValueReferenceType()) {
          type = ctx_.getRValueReferenceType(type);
        }
        types.push_back(type);
      }
      return;
    }
    if (arg.kind == TranslationRule::BoundArg::Kind::kTuple) {
      for (const auto &elem : arg.args) {
        types.push_back(Type(elem));
      }
      return;
    }
    types.push_back(Type(arg));
  }

  clang::QualType Type(const TranslationRule::BoundArg &arg) {
    using Kind = TranslationRule::BoundArg::Kind;
    switch (arg.kind) {
    case Kind::kGeneric:
      return GenericType(arg.generic);
    case Kind::kPath:
      if (arg.args.size() == 1 && arg.name == "LvalueRef") {
        return ctx_.getLValueReferenceType(Type(arg.args[0]));
      }
      if (arg.args.size() == 1 && arg.name == "RvalueRef") {
        return ctx_.getRValueReferenceType(Type(arg.args[0]));
      }
      if (arg.args.size() == 1 && arg.name == "Const") {
        return Type(arg.args[0]).withConst();
      }
      break;
    case Kind::kProjection:
      return Projection(arg);
    case Kind::kTuple:
    case Kind::kAssoc:
    case Kind::kOther:
      break;
    }
    llvm::report_fatal_error(
        llvm::Twine("a requirement bound has an argument with no C++ type: ") +
        arg.name);
  }

  clang::QualType Projection(const TranslationRule::BoundArg &arg) {
    auto *requirement = RuleRegistry::GetRequirement(ctx_, arg.trait_name);
    if (!requirement) {
      llvm::report_fatal_error(llvm::Twine("no requirement for the trait ") +
                               arg.trait_name);
    }
    clang::TypeAliasTemplateDecl *alias = nullptr;
    for (auto *found : requirement->lookup(&ctx_.Idents.get(arg.name))) {
      alias = llvm::dyn_cast<clang::TypeAliasTemplateDecl>(found);
    }
    if (!alias) {
      llvm::report_fatal_error(llvm::Twine("the requirement ") +
                               arg.trait_name + " has no alias template " +
                               arg.name);
    }
    auto loc = alias->getLocation();
    auto self = Type(arg.args[0]);
    clang::TemplateArgumentListInfo args(loc, loc);
    args.addArgument(
        clang::TemplateArgumentLoc(clang::TemplateArgument(self),
                                   ctx_.getTrivialTypeSourceInfo(self, loc)));
    auto type = sema_.CheckTemplateIdType(
        clang::ElaboratedTypeKeyword::None, clang::TemplateName(alias), loc,
        args, /*Scope=*/nullptr, /*ForNestedNameSpecifier=*/false);
    if (type.isNull()) {
      llvm::report_fatal_error(llvm::Twine("the requirement ") +
                               arg.trait_name + "::" + arg.name +
                               " is not met by " + self.getAsString());
    }
    type = type.getCanonicalType();
    if (type->isLValueReferenceType() &&
        type->getPointeeType().isConstQualified()) {
      iterator_references_.insert(type.getAsOpaquePtr());
    }
    return type;
  }

  const clang::FunctionDecl *
  InstantiateFunction(llvm::StringRef trait, clang::FunctionTemplateDecl *tmpl,
                      llvm::ArrayRef<clang::QualType> types, bool required) {
    std::string name = (trait + "::" + tmpl->getName() + "<").str();
    for (size_t i = 0; i < types.size(); ++i) {
      name += (i ? ", " : "") + types[i].getCanonicalType().getAsString();
    }
    name += '>';
    auto loc = tmpl->getLocation();
    clang::TemplateArgumentListInfo explicit_args(loc, loc);
    for (auto type : types) {
      explicit_args.addArgument(
          clang::TemplateArgumentLoc(clang::TemplateArgument(type),
                                     ctx_.getTrivialTypeSourceInfo(type, loc)));
    }
    clang::FunctionDecl *specialization = nullptr;
    clang::sema::TemplateDeductionInfo info(loc);
    if (sema_.DeduceTemplateArguments(tmpl, &explicit_args, specialization,
                                      info) !=
        clang::TemplateDeductionResult::Success) {
      if (required) {
        llvm::report_fatal_error(llvm::Twine("the requirement is not met: ") +
                                 name);
      }
      log() << "optional clause skipped: " << name << '\n';
      return nullptr;
    }
    if (llvm::is_contained(instantiations_, specialization)) {
      return specialization;
    }
    sema_.InstantiateFunctionDefinition(loc, specialization,
                                        /*Recursive=*/true,
                                        /*DefinitionRequired=*/true);
    log() << "requirement instantiated: " << name << '\n';
    instantiations_.push_back(specialization);
    return specialization;
  }

  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  std::set<std::vector<const void *>> &instantiated_;
  std::vector<const clang::FunctionDecl *> &instantiations_;
  std::vector<RuleRegistry::RequirementImpl> &impls_;
  std::set<const void *> &iterator_references_;
  RuleUse use_;
};

} // namespace

static std::string NameKey(const clang::NamedDecl *decl) {
  std::vector<std::string> scopes;
  for (auto scope = decl->getDeclContext(); scope; scope = scope->getParent()) {
    if (auto ns = llvm::dyn_cast<clang::NamespaceDecl>(scope)) {
      if (!ns->isInline() && !ns->isAnonymousNamespace()) {
        scopes.push_back(ns->getNameAsString());
      }
    } else if (auto record = llvm::dyn_cast<clang::RecordDecl>(scope)) {
      scopes.push_back(record->getNameAsString());
    } else if (auto enum_decl = llvm::dyn_cast<clang::EnumDecl>(scope);
               enum_decl && enum_decl->isScoped()) {
      scopes.push_back(enum_decl->getNameAsString());
    }
  }
  std::string key;
  for (const auto &scope : scopes | std::views::reverse) {
    key += scope + '/';
  }
  return key + decl->getNameAsString();
}

std::string ClassKey(const clang::NamedDecl *decl) {
  if (auto alias = llvm::dyn_cast<clang::TypedefNameDecl>(decl)) {
    auto tag = alias->getUnderlyingType()->getAsTagDecl();
    if (!tag) {
      return {};
    }
    decl = tag;
  }
  if (auto spec =
          llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
    decl = spec->getSpecializedTemplate();
  }
  if (auto tag = llvm::dyn_cast<clang::TagDecl>(decl);
      tag && !tag->getIdentifier()) {
    decl = tag->getTypedefNameForAnonDecl();
    if (!decl) {
      return {};
    }
  }
  return NameKey(decl);
}

std::string MemberName(clang::DeclarationName name) {
  if (name.getNameKind() == clang::DeclarationName::CXXConversionFunctionName) {
    return "operator";
  }
  return name.getAsString();
}

std::string MemberKey(const std::string &class_key, const std::string &name) {
  if (class_key.empty()) {
    return {};
  }
  return class_key + '/' + name;
}

std::string ConstructorKey(const std::string &class_key) {
  return MemberKey(class_key, class_key.substr(class_key.rfind('/') + 1));
}

std::string FunctionKey(const clang::FunctionDecl *decl) {
  if (decl->isDefined() && IsUserDefinedDecl(decl)) {
    return {};
  }
  if (auto method = llvm::dyn_cast<clang::CXXMethodDecl>(decl)) {
    auto class_key = ClassKey(method->getParent());
    if (llvm::isa<clang::CXXConstructorDecl>(method)) {
      return ConstructorKey(class_key);
    }
    return MemberKey(class_key, MemberName(method->getDeclName()));
  }
  return NameKey(decl);
}

std::string DeclKey(const clang::NamedDecl *decl) {
  if (auto fn = decl->getAsFunction()) {
    return FunctionKey(fn);
  }
  if (auto var = llvm::dyn_cast<clang::VarDecl>(decl);
      var && var->hasDefinition() != clang::VarDecl::DeclarationOnly &&
      IsUserDefinedDecl(var)) {
    return {};
  }
  if (auto record = llvm::dyn_cast<clang::RecordDecl>(decl->getDeclContext())) {
    return MemberKey(ClassKey(record), MemberName(decl->getDeclName()));
  }
  return NameKey(decl);
}

std::string ExprKey(clang::ASTContext &ctx, const clang::Expr *expr) {
  expr = RuleDecls::SkipImplicit(expr);
  if (auto cast = llvm::dyn_cast<clang::ExplicitCastExpr>(expr)) {
    return ExprKey(ctx, cast->getSubExpr());
  }
  expr = expr->IgnoreParenImpCasts();
  if (llvm::isa<clang::IntegerLiteral, clang::AtomicExpr>(expr) &&
      expr->getBeginLoc().isMacroID()) {
    return clang::Lexer::getImmediateMacroName(
               expr->getBeginLoc(), ctx.getSourceManager(), ctx.getLangOpts())
        .str();
  }
  if (auto call = llvm::dyn_cast<clang::CallExpr>(expr)) {
    if (auto member = llvm::dyn_cast<clang::MemberExpr>(
            call->getCallee()->IgnoreParenImpCasts())) {
      return DeclKey(GetFoundMemberDecl(member));
    }
    if (auto callee = call->getDirectCallee()) {
      return FunctionKey(callee);
    }
    return {};
  }
  if (auto construct = llvm::dyn_cast<clang::CXXConstructExpr>(expr)) {
    return FunctionKey(construct->getConstructor());
  }
  if (llvm::isa<clang::InitListExpr, clang::CXXStdInitializerListExpr>(expr)) {
    if (auto record = expr->getType()->getAsRecordDecl();
        record && !IsUserDefinedDecl(record)) {
      return ConstructorKey(ClassKey(record));
    }
    return {};
  }
  if (auto member = llvm::dyn_cast<clang::MemberExpr>(expr)) {
    if (RuleDecls::GetMacroMemberBase(ctx.getSourceManager(), member)) {
      return clang::Lexer::getImmediateMacroName(member->getMemberLoc(),
                                                 ctx.getSourceManager(),
                                                 ctx.getLangOpts())
          .str();
    }
    return DeclKey(GetFoundMemberDecl(member));
  }
  if (auto ref = llvm::dyn_cast<clang::DeclRefExpr>(expr)) {
    return DeclKey(ref->getDecl());
  }
  if (auto unary = llvm::dyn_cast<clang::UnaryOperator>(expr)) {
    return ExprKey(ctx, unary->getSubExpr());
  }
  return {};
}

std::string TypeKey(clang::QualType type) {
  if (auto decltype_type =
          llvm::dyn_cast<clang::DecltypeType>(type.getTypePtr())) {
    type = decltype_type->getUnderlyingType();
  }
  if (auto typeof_type =
          llvm::dyn_cast<clang::TypeOfExprType>(type.getTypePtr())) {
    type = typeof_type->getUnderlyingExpr()->getType();
  }
  if (auto alias = type->getAs<clang::TypedefType>();
      alias && !type.getCanonicalType()->getAsTagDecl()) {
    return DeclKey(alias->getDecl());
  }
  if (auto sugar = type->getAs<clang::PredefinedSugarType>()) {
    return sugar->getIdentifier()->getName().str();
  }
  if (auto builtin = type->getAs<clang::BuiltinType>()) {
    return builtin->getName(clang::PrintingPolicy(clang::LangOptions())).str();
  }
  if (auto tag = type->getAsTagDecl()) {
    return ClassKey(tag);
  }
  return {};
}

llvm::json::Object ReadIndex(const std::filesystem::path &path) {
  auto buf = llvm::MemoryBuffer::getFile(path.string());
  if (!buf) {
    llvm::errs() << "Missing rule index " << path.string() << '\n';
    llvm::report_fatal_error("cannot read the rule index");
  }
  auto parsed = llvm::json::parse((*buf)->getBuffer());
  if (!parsed) {
    llvm::errs() << "Failed to parse rule index: " << path.string() << ": "
                 << llvm::toString(parsed.takeError()) << '\n';
    llvm::report_fatal_error("cannot parse the rule index");
  }
  auto index = parsed->getAsObject();
  if (!index) {
    llvm::errs() << "Rule index is not an object: " << path.string() << '\n';
    llvm::report_fatal_error("cannot parse the rule index");
  }
  return std::move(*index);
}

namespace {
constexpr const char *kLibraryNamespace = "cpp2rust_library";

// The prefix of the functions of the library that throw exceptions, and replace
// the rules of those of the same name in a program that catches exceptions.
constexpr const char *kThrowing = "throwing_";

// The definitions in rules/<dir>/library.h.
// More than any of the library.h files has.
constexpr size_t kLinesOfLibraryFile = 100000;

struct LibraryFile {
  // Whether it is for the streams, which have headers of their own if the
  // program uses these.
  bool is_for_streams = false;
  // The #include lines, which can't be in the namespace of the definitions.
  std::string includes;
  std::string definitions;
};

const std::vector<LibraryFile> &LibraryFiles() {
  static const std::vector<LibraryFile> files = [] {
    std::vector<std::filesystem::path> paths;
    for (const auto &dir : std::filesystem::directory_iterator(RULES_SRC_DIR)) {
      if (auto path = dir.path() / "library.h"; std::filesystem::exists(path)) {
        paths.push_back(std::move(path));
      }
    }
    llvm::sort(paths);
    std::vector<LibraryFile> files;
    for (const auto &path : paths) {
      auto buf = llvm::MemoryBuffer::getFile(path.string());
      if (!buf) {
        llvm::report_fatal_error(llvm::Twine("cannot read ") + path.string());
      }
      auto &file = files.emplace_back();
      file.is_for_streams =
          HasStreamRules(path.parent_path().filename().string());
      for (auto line : llvm::split((*buf)->getBuffer(), '\n')) {
        auto &text =
            line.starts_with("#include") ? file.includes : file.definitions;
        text += line;
        text += '\n';
      }
    }
    return files;
  }();
  return files;
}

// The file of the library that defines the functions with a name.
std::optional<size_t> FindInLibrary(llvm::StringRef name) {
  static const llvm::StringMap<size_t> names = [] {
    llvm::StringMap<size_t> names;
    for (const auto &[i, file] : llvm::enumerate(LibraryFiles())) {
      llvm::StringRef text = file.definitions;
      for (size_t open = text.find('('); open != llvm::StringRef::npos;
           open = text.find('(', open + 1)) {
        auto begin = text.take_front(open).find_last_not_of(
            "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_0123456789");
        // Others may only call it.
        auto before = text.take_front(begin + 1);
        if (!before.ends_with("::") && !before.ends_with(".") &&
            !before.ends_with("->")) {
          names.try_emplace(text.slice(begin + 1, open), i);
        }
      }
    }
    return names;
  }();
  auto it = names.find(name);
  if (it == names.end() ||
      (UsesStreamLibrary() && LibraryFiles()[it->second].is_for_streams)) {
    return std::nullopt;
  }
  return it->second;
}

// Redirects the calls to the functions of the standard library to the
// definitions of the library of cpp2rust. The one of a member of a class, or of
// an operator, has the name of the class as a prefix, and takes the object.
class LibraryRedirector : public ProgramVisitor<LibraryRedirector> {
public:
  // The requirements are functions that the rules call.
  LibraryRedirector(
      clang::Sema &sema, const std::set<size_t> &loaded_files,
      const std::vector<const clang::FunctionDecl *> &requirements)
      : sema_(sema), ctx_(sema.Context), loaded_files_(loaded_files),
        requirements_(requirements) {
    if (!ctx_.getLangOpts().CPlusPlus) {
      return;
    }
    CollectCatches(ctx_);
    clang::LookupResult result(sema, &ctx_.Idents.get(kLibraryNamespace),
                               clang::SourceLocation(),
                               clang::Sema::LookupNamespaceName);
    if (sema.LookupQualifiedName(result, ctx_.getTranslationUnitDecl())) {
      library_ = result.getAsSingle<clang::NamespaceDecl>();
    }
  }

  bool shouldVisitImplicitCode() const { return true; }

  // The files of the library that the program needs and aren't loaded.
  const std::set<size_t> &NeededFiles() const { return needed_files_; }

  // Redirects the calls of the program, and those of the definitions that they
  // instantiate. The templates that no rule is written for are redirected by
  // name, and other uses if none of the rules, which are loaded, matches them.
  // Returns whether there were any.
  bool Run(bool rules_loaded) {
    rules_loaded_ = rules_loaded;
    bool any = false;
    do {
      any |= redirected_;
      redirected_ = false;
      // The virtual functions of a class are instantiated with its table.
      sema_.DefineUsedVTables();
      sema_.PerformPendingInstantiations();
      TraverseDecl(ctx_.getTranslationUnitDecl());
      if (rules_loaded_) {
        for (const auto *requirement : requirements_) {
          TraverseStmt(const_cast<clang::Stmt *>(requirement->getBody()));
        }
      }
      sema_.PerformPendingInstantiations();
    } while (redirected_);
    return any;
  }

  bool TraverseDecl(clang::Decl *decl) {
    // A throwing function calls the one that it replaces.
    auto *function = llvm::dyn_cast_or_null<clang::FunctionDecl>(decl);
    ScopedValue throwing(throwing_,
                         function && function->getIdentifier() &&
                                 function->getName().starts_with(kThrowing)
                             ? function->getName()
                             : throwing_);
    if (decl &&
        !llvm::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(decl) &&
        !decl->getParentFunctionOrMethod() &&
        ctx_.getSourceManager().isInSystemHeader(decl->getLocation())) {
      return true;
    }
    if (!ForEachHiddenSpecialization(
            decl, [&](clang::Decl *spec) { return TraverseDecl(spec); })) {
      return false;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitCallExpr(clang::CallExpr *call) {
    auto *callee = call->getDirectCallee();
    if (rules_loaded_ || !callee || call->isTypeDependent() ||
        call->isValueDependent() || !callee->isInStdNamespace() ||
        !callee->getIdentifier() || !callee->getPrimaryTemplate()) {
      return true;
    }
    auto name = callee->getName().str();
    if (auto throwing = GetThrowing(name)) {
      name = *throwing;
    } else if (!IsLoaded(name) ||
               (name == "make_pair" && !NeedsLibraryPair(call))) {
      return true;
    }
    if (auto *definition = GetDefinition(name, callee, call->getBeginLoc())) {
      auto *ref = sema_.BuildDeclRefExpr(definition, definition->getType(),
                                         clang::VK_LValue,
                                         call->getCallee()->getBeginLoc());
      call->setCallee(clang::ImplicitCastExpr::Create(
          ctx_, ctx_.getPointerType(definition->getType()),
          clang::CK_FunctionToPointerDecay, ref, /*BasePath=*/nullptr,
          clang::VK_PRValue, clang::FPOptionsOverride()));
      redirected_ = true;
    }
    return true;
  }

  bool VisitStmt(clang::Stmt *stmt) {
    if (!rules_loaded_) {
      return true;
    }
    if (auto *call = llvm::dyn_cast<clang::CallExpr>(stmt)) {
      kept_.insert(call->getCallee()->IgnoreParenImpCasts());
      // The rule for the output of a manipulator, like std::endl, names it.
      if (auto *op = llvm::dyn_cast<clang::CXXOperatorCallExpr>(call);
          op && (op->getOperator() == clang::OO_LessLess ||
                 op->getOperator() == clang::OO_GreaterGreater)) {
        auto *arg = call->getArg(call->getNumArgs() - 1)->IgnoreParenImpCasts();
        if (llvm::isa<clang::DeclRefExpr>(arg)) {
          kept_.insert(arg);
        }
      }
    }
    if (auto *allocation = llvm::dyn_cast<clang::CXXNewExpr>(stmt)) {
      CheckArraySize(allocation);
    }
    for (auto &child : stmt->children()) {
      auto *expr = llvm::dyn_cast_or_null<clang::Expr>(child);
      if (auto *ref = llvm::dyn_cast_or_null<clang::DeclRefExpr>(expr)) {
        child = RedirectFunctionReference(ref);
        continue;
      }
      if (!ctx_.getLangOpts().CPlusPlus) {
        continue;
      }
      RedirectMemberPointer(expr);
      if (auto *rewritten =
              llvm::dyn_cast_or_null<clang::CXXRewrittenBinaryOperator>(expr)) {
        child = RedirectRewritten(rewritten);
        continue;
      }
      if (auto *call = expr ? Redirect(expr) : nullptr) {
        auto *bind = llvm::dyn_cast<clang::CXXBindTemporaryExpr>(call);
        child = bind && llvm::isa<clang::CXXBindTemporaryExpr>(stmt)
                    ? bind->getSubExpr()
                    : call;
      }
    }
    return true;
  }

  // Its operand isn't evaluated.
  bool TraverseDecltypeTypeLoc(clang::DecltypeTypeLoc, bool = true) {
    return true;
  }

  bool VisitVarDecl(clang::VarDecl *var) {
    if (!rules_loaded_ || !ctx_.getLangOpts().CPlusPlus) {
      return true;
    }
    // Those of the other variables are children of statements.
    if (var->hasGlobalStorage() && var->hasInit() &&
        !var->getInit()->isValueDependent()) {
      if (auto *call = Redirect(var->getInit())) {
        var->setInit(call);
      }
    }
    return true;
  }

  bool VisitCXXConstructorDecl(clang::CXXConstructorDecl *ctor) {
    if (!rules_loaded_) {
      return true;
    }
    if (ctor->isDependentContext()) {
      return true;
    }
    std::vector<clang::CXXCtorInitializer *> inits(ctor->init_begin(),
                                                   ctor->init_end());
    bool changed = false;
    for (auto *&init : inits) {
      if (!init->isMemberInitializer() && !init->isBaseInitializer()) {
        continue;
      }
      if (auto *call = Redirect(init->getInit())) {
        init = init->isBaseInitializer()
                   ? new (ctx_) clang::CXXCtorInitializer(
                         ctx_, init->getTypeSourceInfo(), init->isBaseVirtual(),
                         init->getLParenLoc(), call, init->getRParenLoc(),
                         clang::SourceLocation())
                   : new (ctx_) clang::CXXCtorInitializer(
                         ctx_, init->getMember(), init->getMemberLocation(),
                         init->getLParenLoc(), call, init->getRParenLoc());
        changed = true;
      }
    }
    if (changed) {
      auto **array = new (ctx_) clang::CXXCtorInitializer *[inits.size()];
      llvm::copy(inits, array);
      ctor->setCtorInitializers(array);
    }
    return true;
  }

private:
  // Whether the library defines functions with a name, which are loaded. If
  // they aren't, they are needed.
  bool IsLoaded(llvm::StringRef name) {
    auto file = FindInLibrary(name);
    if (!file) {
      return false;
    }
    if (library_ && !library_->lookup(&ctx_.Idents.get(name)).empty()) {
      return true;
    }
    // One that is loaded lacks it in this version of C++.
    if (!loaded_files_.contains(*file)) {
      needed_files_.insert(*file);
    }
    return false;
  }

  // The name of the function of the library for a member of a class of std, or
  // for another function that takes an object of the class. Without a class, it
  // is for a function that isn't a template.
  // The iterators of libstdc++ aren't in std.
  static bool IsInLibraryNamespace(const clang::Decl *decl) {
    auto *ns = llvm::dyn_cast<clang::NamespaceDecl>(
        decl->getDeclContext()->getEnclosingNamespaceContext());
    return decl->isInStdNamespace() ||
           (ns && (ns->getName() == "__gnu_cxx" ||
                   ns->getName() == "__exception_ptr"));
  }

  static std::string GetLibraryName(const clang::CXXRecordDecl *record,
                                    const clang::FunctionDecl *callee) {
    if (record && (!IsInLibraryNamespace(record) || !record->getIdentifier())) {
      record = nullptr;
    }
    std::string name;
    if (llvm::isa<clang::CXXConstructorDecl>(callee)) {
      name = "construct";
    } else if (auto op = callee->getOverloadedOperator()) {
      name = std::string("operator_") + GetOperatorName(op);
    } else if (llvm::isa<clang::CXXConversionDecl>(callee)) {
      name = "convert";
    } else if (auto *suffix = callee->getLiteralIdentifier()) {
      name = ("literal_" + suffix->getName()).str();
    } else if (callee->getIdentifier()) {
      // A class may have a member with the name of the function.
      name = record && !llvm::isa<clang::CXXMethodDecl>(callee) ? "std_" : "";
      name += callee->getName();
    } else {
      return {};
    }
    if (record) {
      return (record->getName() + "_" + name).str();
    }
    return callee->getPrimaryTemplate() ||
                   llvm::isa<clang::CXXMethodDecl>(callee)
               ? std::string()
               : name;
  }

  static const char *GetOperatorName(clang::OverloadedOperatorKind op) {
    switch (op) {
#define OVERLOADED_OPERATOR(Name, Spelling, Token, Unary, Binary, MemberOnly)  \
  case clang::OO_##Name:                                                       \
    return #Name;
#include <clang/Basic/OperatorKinds.def>
    default:
      return "";
    }
  }

  // A reference to a function that has a translation rule, other than to call
  // it, refers to a function of the program that calls it.
  clang::Expr *RedirectFunctionReference(clang::DeclRefExpr *ref) {
    auto *function = llvm::dyn_cast<clang::FunctionDecl>(ref->getDecl());
    if (!function || kept_.contains(ref) || ref->isInstantiationDependent() ||
        (function->isVariadic() && !GetFunctionOfList(function)) ||
        llvm::isa<clang::CXXMethodDecl>(function) ||
        IsUserDefinedDecl(function) || !function->getIdentifier() ||
        !function->getType()->isFunctionProtoType() ||
        !RuleRegistry::HasExprRule(function) ||
        Mapper::HasFunctionOfRuntime(function)) {
      return ref;
    }
    auto loc = ref->getLocation();
    auto *&wrapper = wrappers_[function->getCanonicalDecl()];
    if (!wrapper) {
      wrapper = MakeWrapper(function, loc);
      redirected_ = true;
    }
    return sema_.BuildDeclRefExpr(wrapper, wrapper->getType(), clang::VK_LValue,
                                  loc);
  }

  // The function that takes the arguments of a variadic function as a va_list,
  // like vprintf for printf.
  clang::FunctionDecl *GetFunctionOfList(const clang::FunctionDecl *function) {
    if (!function->getIdentifier() || function->getNumParams() == 0) {
      return nullptr;
    }
    auto &name = ctx_.Idents.get("v" + function->getName().str());
    for (auto *decl : ctx_.getTranslationUnitDecl()->lookup(&name)) {
      auto *candidate = llvm::dyn_cast<clang::FunctionDecl>(decl);
      if (candidate && !IsUserDefinedDecl(candidate) &&
          candidate->getNumParams() == function->getNumParams() + 1) {
        return candidate;
      }
    }
    return nullptr;
  }

  // The declaration of a va_list and its start, which add the va_list to the
  // arguments.
  llvm::SmallVector<clang::Stmt *>
  StartList(clang::FunctionDecl *wrapper,
            llvm::SmallVectorImpl<clang::Expr *> &args,
            clang::SourceLocation loc) {
    auto type = ctx_.getTypedefType(clang::ElaboratedTypeKeyword::None,
                                    std::nullopt, ctx_.getBuiltinVaListDecl());
    auto *list = clang::VarDecl::Create(
        ctx_, wrapper, loc, loc, &ctx_.Idents.get("list"), type,
        ctx_.getTrivialTypeSourceInfo(type), clang::SC_None);
    wrapper->addDecl(list);
    auto refer = [&] {
      return sema_.BuildDeclRefExpr(list, type, clang::VK_LValue, loc);
    };
    clang::Expr *start_args[] = {refer(), args.back()};
    auto *start = sema_.BuildBuiltinCallExpr(
        loc, clang::Builtin::BI__builtin_va_start, start_args);
    args.push_back(refer());
    return {new (ctx_) clang::DeclStmt(clang::DeclGroupRef(list), loc, loc),
            start};
  }

  // A pointer to a member function that isn't translated refers to a function
  // of the program that calls it, too, whose first parameter is the object.
  void RedirectMemberPointer(clang::Expr *expr) {
    auto *address = llvm::dyn_cast_or_null<clang::UnaryOperator>(expr);
    if (!address || address->getOpcode() != clang::UO_AddrOf ||
        !address->getType()->isMemberFunctionPointerType()) {
      return;
    }
    auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(
        address->getSubExpr()->IgnoreParens());
    auto *method =
        ref ? llvm::dyn_cast<clang::CXXMethodDecl>(ref->getDecl()) : nullptr;
    if (!method || IsUserDefinedDecl(method) || method->isVariadic() ||
        method->getRefQualifier() == clang::RQ_RValue) {
      return;
    }
    auto *&wrapper = wrappers_[method->getCanonicalDecl()];
    if (!wrapper) {
      wrapper = MakeWrapper(method, ref->getLocation());
      redirected_ = true;
    }
    ref->setDecl(wrapper);
  }

  // The type of a function with the object of a member function as its first
  // parameter.
  clang::QualType GetWrapperType(const clang::CXXMethodDecl *method) {
    auto *proto = method->getType()->castAs<clang::FunctionProtoType>();
    llvm::SmallVector<clang::QualType> params = {ctx_.getLValueReferenceType(
        ctx_.getQualifiedType(ctx_.getCanonicalTagType(method->getParent()),
                              method->getMethodQualifiers()))};
    llvm::append_range(params, proto->param_types());
    return ctx_.getFunctionType(proto->getReturnType(), params, {});
  }

  static std::string GetWrapperName(const clang::FunctionDecl *function) {
    std::string name = "operator";
    if (function->getIdentifier()) {
      name = function->getName();
    } else if (auto op = function->getOverloadedOperator()) {
      name = std::string("operator_") + GetOperatorName(op);
    }
    return name + "_pointer";
  }

  // The call of a wrapper, whose arguments are its parameters.
  clang::ExprResult CallWrapped(clang::FunctionDecl *function,
                                llvm::MutableArrayRef<clang::Expr *> args,
                                clang::SourceLocation loc) {
    if (auto *method = llvm::dyn_cast<clang::CXXMethodDecl>(function)) {
      auto *callee = clang::MemberExpr::Create(
          ctx_, args[0], /*IsArrow=*/false, loc,
          clang::NestedNameSpecifierLoc(), loc, method,
          clang::DeclAccessPair::make(method, clang::AS_public),
          clang::DeclarationNameInfo(method->getDeclName(), loc), nullptr,
          ctx_.BoundMemberTy, clang::VK_PRValue, clang::OK_Ordinary,
          clang::NOUR_None);
      return sema_.BuildCallExpr(nullptr, callee, loc, args.drop_front(), loc);
    }
    auto *callee = sema_.BuildDeclRefExpr(function, function->getType(),
                                          clang::VK_LValue, loc);
    kept_.insert(callee);
    return sema_.BuildCallExpr(nullptr, callee, loc, args, loc);
  }

  // The type of the function with the first member of each transparent union,
  // such as the pointers to addresses of sockets, in place of the union.
  clang::QualType GetPlainType(const clang::FunctionDecl *function) const {
    auto *proto = function->getType()->castAs<clang::FunctionProtoType>();
    llvm::SmallVector<clang::QualType> params(proto->param_types());
    bool has_union = false;
    for (auto &param : params) {
      auto *record = param->getAsRecordDecl();
      if (record && record->hasAttr<clang::TransparentUnionAttr>()) {
        param = (*record->field_begin())->getType().getUnqualifiedType();
        has_union = true;
      }
    }
    return has_union ? ctx_.getFunctionType(proto->getReturnType(), params,
                                            proto->getExtProtoInfo())
                     : function->getType();
  }

  clang::FunctionDecl *MakeWrapper(clang::FunctionDecl *function,
                                   clang::SourceLocation loc) {
    // A macro of a system header may name the function, as basename does.
    loc = ctx_.getSourceManager().getExpansionLoc(loc);
    auto *unit = ctx_.getTranslationUnitDecl();
    auto *method = llvm::dyn_cast<clang::CXXMethodDecl>(function);
    auto type = method ? GetWrapperType(method) : GetPlainType(function);
    auto &name = ctx_.Idents.get(GetWrapperName(function));
    auto *wrapper = clang::FunctionDecl::Create(
        ctx_, unit, loc, loc, &name, type, ctx_.getTrivialTypeSourceInfo(type),
        clang::SC_Static);
    clang::Sema::ContextRAII context(sema_, wrapper);
    llvm::SmallVector<clang::ParmVarDecl *> params;
    llvm::SmallVector<clang::Expr *> args;
    for (auto param_type :
         type->castAs<clang::FunctionProtoType>()->param_types()) {
      auto &param_name = ctx_.Idents.get("arg" + std::to_string(params.size()));
      auto *param = clang::ParmVarDecl::Create(
          ctx_, wrapper, loc, loc, &param_name, param_type,
          ctx_.getTrivialTypeSourceInfo(param_type), clang::SC_None, nullptr);
      param->setScopeInfo(0, params.size());
      params.push_back(param);
      clang::Expr *arg = sema_.BuildDeclRefExpr(
          param, param_type.getNonReferenceType(), clang::VK_LValue, loc);
      if (param_type->isRValueReferenceType()) {
        arg = clang::CXXStaticCastExpr::Create(
            ctx_, param_type.getNonReferenceType(), clang::VK_XValue,
            clang::CK_NoOp, arg, nullptr,
            ctx_.getTrivialTypeSourceInfo(param_type),
            clang::FPOptionsOverride(), loc, loc, {});
      }
      args.push_back(arg);
    }
    wrapper->setParams(params);
    llvm::SmallVector<clang::Stmt *> body;
    if (function->isVariadic()) {
      body = StartList(wrapper, args, loc);
      function = GetFunctionOfList(function);
    }
    auto call = CallWrapped(function, args, loc);
    assert(!call.isInvalid() && "cannot call the function of a pointer");
    body.push_back(clang::ReturnStmt::Create(ctx_, loc, call.get(), nullptr));
    wrapper->setBody(clang::CompoundStmt::Create(
        ctx_, body, clang::FPOptionsOverride(), loc, loc));
    unit->addDecl(wrapper);
    return wrapper;
  }

  // The call that a member call, a construction, or a call of a function with
  // no template arguments to match, is redirected to, if any.
  // The operator of a rewritten expression has to be an operator call, so an
  // expression whose operator is redirected becomes what it is rewritten to.
  clang::Expr *RedirectRewritten(clang::CXXRewrittenBinaryOperator *expr) {
    if (expr->isInstantiationDependent()) {
      return expr;
    }
    const auto *inner = expr->getDecomposedForm().InnerBinOp->IgnoreImplicit();
    if (HasRule(expr)) {
      kept_.insert(inner);
      return expr;
    }
    auto range = expr->getSourceRange();
    llvm::SmallVector<clang::Stmt *> pending = {expr->getSemanticForm()};
    while (!pending.empty()) {
      for (auto &child : pending.pop_back_val()->children()) {
        auto *operand = llvm::dyn_cast_or_null<clang::Expr>(child);
        if (operand && operand->IgnoreImplicit() == inner) {
          auto *call = Redirect(const_cast<clang::Expr *>(inner));
          if (!call) {
            return expr;
          }
          child = call;
          return new (ctx_) clang::ParenExpr(range.getBegin(), range.getEnd(),
                                             expr->getSemanticForm());
        }
        if (operand) {
          pending.push_back(operand);
        }
      }
    }
    return expr;
  }

  // Of the construction, for a cast that asks for it.
  bool HasRule(const clang::Expr *expr) {
    while (true) {
      if (RuleRegistry::Search(ctx_, expr).first) {
        return true;
      }
      if (auto *cast = llvm::dyn_cast<clang::CastExpr>(expr)) {
        expr = cast->getSubExpr();
      } else if (auto *bind =
                     llvm::dyn_cast<clang::CXXBindTemporaryExpr>(expr)) {
        expr = bind->getSubExpr();
      } else {
        return false;
      }
    }
  }

  // The name of the function that throws in place of the one with a name, if
  // the library defines it and the program needs it.
  std::optional<std::string> GetThrowing(const std::string &name) {
    if (!CatchesExceptions() || name.empty()) {
      return std::nullopt;
    }
    auto throwing = kThrowing + name;
    return throwing != throwing_ && IsLoaded(throwing) ? std::optional(throwing)
                                                       : std::nullopt;
  }

  // Passes the length of an array that is allocated to a function that throws
  // if it is too large.
  void CheckArraySize(clang::CXXNewExpr *expr) {
    constexpr const char *kName = "checked_array_size";
    auto size = expr->getArraySize();
    auto *allocate = expr->getOperatorNew();
    if (!CatchesExceptions() || !size || !*size || !allocate ||
        !allocate->isReplaceableGlobalAllocationFunction() ||
        IsUserDefinedDecl(allocate) || expr->shouldNullCheckAllocation() ||
        expr->isInstantiationDependent() ||
        (*size)->isIntegerConstantExpr(ctx_) || !IsLoaded(kName)) {
      return;
    }
    auto *call =
        llvm::dyn_cast<clang::CallExpr>((*size)->IgnoreParenImpCasts());
    if (auto *callee = call ? call->getDirectCallee() : nullptr;
        callee && callee->getIdentifier() && callee->getName() == kName) {
      return;
    }
    auto loc = (*size)->getExprLoc();
    clang::TemplateArgumentListInfo template_args(loc, loc);
    template_args.addArgument(sema_.getTrivialTemplateArgumentLoc(
        expr->getAllocatedType(), clang::QualType(), loc));
    if (auto *checked = CallLibrary(kName, &template_args, *size, loc)) {
      *expr->raw_arg_begin() = checked;
    }
  }

  // An array whose allocation doesn't throw. It fails if the array is too
  // large.
  clang::Expr *RedirectNothrowNew(clang::CXXNewExpr *expr) {
    auto size = expr->getArraySize();
    auto *allocate = expr->getOperatorNew();
    if (!size || !*size || !allocate || IsUserDefinedDecl(allocate) ||
        !allocate->isReplaceableGlobalAllocationFunction() ||
        !expr->shouldNullCheckAllocation() ||
        (*size)->isIntegerConstantExpr(ctx_) || (*size)->HasSideEffects(ctx_)) {
      return nullptr;
    }
    // One that was checked already has a cast that changes nothing.
    if (auto *cast = llvm::dyn_cast<clang::ImplicitCastExpr>(*size);
        cast && cast->getCastKind() == clang::CK_NoOp) {
      return nullptr;
    }
    auto loc = expr->getExprLoc();
    auto type = (*size)->getType();
    *expr->raw_arg_begin() = clang::ImplicitCastExpr::Create(
        ctx_, type, clang::CK_NoOp, *size, /*BasePath=*/nullptr,
        clang::VK_PRValue, clang::FPOptionsOverride());
    llvm::APInt limit(ctx_.getIntWidth(type), 1);
    limit = limit.shl(47).udiv(
        ctx_.getTypeSizeInChars(expr->getAllocatedType()).getQuantity());
    auto *is_small = clang::BinaryOperator::Create(
        ctx_, *size, clang::IntegerLiteral::Create(ctx_, limit, type, loc),
        clang::BO_LT, ctx_.BoolTy, clang::VK_PRValue, clang::OK_Ordinary, loc,
        clang::FPOptionsOverride());
    auto *null = clang::ImplicitCastExpr::Create(
        ctx_, expr->getType(), clang::CK_NullToPointer,
        new (ctx_) clang::CXXNullPtrLiteralExpr(ctx_.NullPtrTy, loc),
        /*BasePath=*/nullptr, clang::VK_PRValue, clang::FPOptionsOverride());
    redirected_ = true;
    return new (ctx_)
        clang::ParenExpr(loc, loc,
                         new (ctx_) clang::ConditionalOperator(
                             is_small, loc, expr, loc, null, expr->getType(),
                             clang::VK_PRValue, clang::OK_Ordinary));
  }

  // A dynamic_cast to a reference, which throws if it fails.
  clang::Expr *RedirectDynamicCast(clang::CXXDynamicCastExpr *cast) {
    constexpr const char *kName = "dynamic_cast_or_throw";
    if (!CatchesExceptions() || !cast->isGLValue() ||
        cast->getCastKind() != clang::CK_Dynamic || !IsLoaded(kName)) {
      return nullptr;
    }
    auto loc = cast->getExprLoc();
    clang::TemplateArgumentListInfo template_args(loc, loc);
    template_args.addArgument(sema_.getTrivialTemplateArgumentLoc(
        cast->getTypeAsWritten(), clang::QualType(), loc));
    return CallLibrary(kName, &template_args, cast->getSubExpr(), loc);
  }

  // A typeid, whose operand is translated to the name of a type.
  clang::Expr *RedirectTypeid(clang::CXXTypeidExpr *expr) {
    constexpr const char *kName = "type_info_of";
    auto pointer = ctx_.getPointerType(ctx_.CharTy.withConst());
    if (ctx_.hasSameType(expr->getType(), pointer) || !IsLoaded(kName)) {
      return nullptr;
    }
    clang::Expr *name = nullptr;
    if (!expr->isTypeOperand() && expr->isPotentiallyEvaluated()) {
      name = new (ctx_) clang::CXXTypeidExpr(pointer, expr->getExprOperand(),
                                             expr->getSourceRange());
      name->setValueKind(clang::VK_PRValue);
    } else {
      auto type = expr->isTypeOperand() ? expr->getTypeOperand(ctx_)
                                        : expr->getExprOperand()->getType();
      auto text = GetExceptionTypeName(ctx_, type);
      name = clang::StringLiteral::Create(
          ctx_, text, clang::StringLiteralKind::Ordinary, /*Pascal=*/false,
          ctx_.getStringLiteralArrayType(ctx_.CharTy, text.size()),
          expr->getExprLoc());
    }
    return CallLibrary(kName, /*template_args=*/nullptr, name,
                       expr->getExprLoc());
  }

  // A call of a function of the library that is loaded.
  clang::Expr *CallLibrary(const char *name,
                           clang::TemplateArgumentListInfo *template_args,
                           clang::Expr *arg, clang::SourceLocation loc) {
    clang::LookupResult result(sema_, &ctx_.Idents.get(name), loc,
                               clang::Sema::LookupOrdinaryName);
    for (auto *found : library_->lookup(&ctx_.Idents.get(name))) {
      result.addDecl(found);
    }
    result.resolveKind();
    auto ref = sema_.BuildTemplateIdExpr(clang::CXXScopeSpec(), loc, result,
                                         /*RequiresADL=*/false, template_args);
    auto call = sema_.BuildCallExpr(/*S=*/nullptr, ref.get(), loc, arg, loc);
    if (call.isInvalid()) {
      return nullptr;
    }
    redirected_ = true;
    return call.get();
  }

  clang::Expr *Redirect(clang::Expr *expr) {
    if (expr->isInstantiationDependent() || kept_.contains(expr)) {
      return nullptr;
    }
    if (auto *cast = llvm::dyn_cast<clang::CXXDynamicCastExpr>(expr)) {
      return RedirectDynamicCast(cast);
    }
    if (auto *type_id = llvm::dyn_cast<clang::CXXTypeidExpr>(expr)) {
      return RedirectTypeid(type_id);
    }
    if (auto *allocation = llvm::dyn_cast<clang::CXXNewExpr>(expr)) {
      return RedirectNothrowNew(allocation);
    }
    const clang::FunctionDecl *callee = nullptr;
    const clang::CXXRecordDecl *record = nullptr;
    llvm::SmallVector<clang::Expr *> args;
    if (auto *call = llvm::dyn_cast<clang::CallExpr>(expr)) {
      callee = call->getDirectCallee();
      if (auto *member = llvm::dyn_cast<clang::CXXMemberCallExpr>(call);
          member && callee) {
        auto *object = member->getImplicitObjectArgument();
        if (!object) {
          return nullptr;
        }
        args.push_back(object);
        auto classes = RuleKeys::GetClassesOfObject(object);
        for (auto *type : classes) {
          record = type;
          if (IsInLibraryNamespace(type)) {
            break;
          }
        }
        // The function takes an object of the class, not of its internal base.
        if (record != classes.back()) {
          args.back() = object->IgnoreParenImpCasts();
        }
      }
      llvm::append_range(args, call->arguments());
      if (auto *method = llvm::dyn_cast_or_null<clang::CXXMethodDecl>(callee);
          method && method->isStatic()) {
        record = method->getParent();
      }
      if (callee && !record) {
        for (auto *arg : args) {
          if (auto *type = arg->getType()->getAsCXXRecordDecl();
              type && IsInLibraryNamespace(type)) {
            record = type;
            break;
          }
        }
      }
    } else {
      // A construction may be the operand of the cast that asks for it.
      auto *inner = expr;
      if (auto *cast = llvm::dyn_cast<clang::CastExpr>(inner);
          cast && cast->getCastKind() == clang::CK_ConstructorConversion) {
        inner = cast->getSubExpr();
      }
      if (auto *bind = llvm::dyn_cast<clang::CXXBindTemporaryExpr>(inner);
          bind && inner != expr) {
        inner = bind->getSubExpr();
      }
      if (auto *construct = llvm::dyn_cast<clang::CXXConstructExpr>(inner);
          construct &&
          construct->getConstructionKind() !=
              clang::CXXConstructionKind::Delegating &&
          construct->getType()->isRecordType()) {
        callee = construct->getConstructor();
        record = construct->getConstructor()->getParent();
        llvm::append_range(args, construct->arguments());
      }
    }
    // A member is in its class.
    auto *method = llvm::dyn_cast_or_null<clang::CXXMethodDecl>(callee);
    if (!callee) {
      return nullptr;
    }
    bool allocates = callee->isReplaceableGlobalAllocationFunction() &&
                     !IsUserDefinedDecl(callee);
    if (!allocates &&
        (!(method ? IsInLibraryNamespace(method->getParent())
                  : IsInLibraryNamespace(callee)) ||
         !ctx_.getSourceManager().isInSystemHeader(callee->getLocation()))) {
      return nullptr;
    }
    for (const auto &name :
         {GetLibraryName(record, callee), GetLibraryName(nullptr, callee)}) {
      // A container of a constant number of elements isn't too large.
      if (!args.empty() && llvm::isa<clang::CXXConstructorDecl>(callee) &&
          args[0]->isIntegerConstantExpr(ctx_) &&
          args[0]->EvaluateKnownConstInt(ctx_).getActiveBits() < 32) {
        break;
      }
      if (auto throwing = GetThrowing(name)) {
        if (auto *call = BuildCall(*throwing, expr, callee, args)) {
          return call;
        }
      }
    }
    std::string suffix;
    if (llvm::any_of(args,
                     [](auto *arg) {
                       auto *lambda = arg->getType()->getAsCXXRecordDecl();
                       return lambda && lambda->isGenericLambda();
                     }) ||
        ConvertsElements(args)) {
      suffix = "_generic";
    } else if (llvm::any_of(args, [&](auto *arg) {
                 return IsIteratorToValues(arg->getType(), record);
               })) {
      suffix = "_values";
    }
    if (!suffix.empty()) {
      for (auto name : {GetLibraryName(record, callee),
                        callee->getDeclName().getAsString()}) {
        name += suffix;
        if (IsLoaded(name)) {
          if (auto *call = BuildCall(name, expr, callee, args)) {
            return call;
          }
        }
      }
    }
    if (!IsPairOfClasses(callee) && HasRule(expr)) {
      return nullptr;
    }
    for (const auto &name :
         {GetLibraryName(record, callee), GetLibraryName(nullptr, callee)}) {
      if (!name.empty() && IsLoaded(name)) {
        if (auto *call = BuildCall(name, expr, callee, args)) {
          return call;
        }
        break;
      }
    }
    if (needed_files_.empty() && UsesStream(callee)) {
      RequireStreamLibrary();
    }
    return nullptr;
  }

  // Whether a function of the arguments converts the elements of the first one,
  // a container or an iterator, to its parameters with a function, which a rule
  // that calls it with the elements doesn't.
  bool ConvertsElements(llvm::ArrayRef<clang::Expr *> args) const {
    if (args.size() < 2) {
      return false;
    }
    auto element = GetElementType(args[0]->getType());
    if (element.isNull() || element->isDependentType()) {
      return false;
    }
    return llvm::any_of(args.drop_front(), [&](const auto *arg) {
      return llvm::any_of(
          GetParametersOfCallable(arg->getType()), [&](clang::QualType param) {
            auto type = param.getNonReferenceType();
            if (type->isDependentType() ||
                ctx_.hasSameUnqualifiedType(type, element)) {
              return false;
            }
            auto *to = type->getAsCXXRecordDecl();
            auto *from = element->getAsCXXRecordDecl();
            return (to || from) && !(to && from && from->hasDefinition() &&
                                     from->isDerivedFrom(to));
          });
    });
  }

  clang::QualType GetElementType(clang::QualType type) const {
    type = type.getNonReferenceType();
    if (type->isPointerType()) {
      return type->getPointeeType();
    }
    auto *record = type->getAsCXXRecordDecl();
    if (!record || !record->hasDefinition()) {
      return {};
    }
    for (auto *found : record->lookup(
             ctx_.DeclarationNames.getCXXOperatorName(clang::OO_Star))) {
      if (auto *method = llvm::dyn_cast<clang::CXXMethodDecl>(found);
          method && method->getNumParams() == 0) {
        return method->getReturnType().getNonReferenceType();
      }
    }
    auto *spec = llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(record);
    if (!spec || spec->getTemplateArgs().size() == 0 ||
        spec->getTemplateArgs()[0].getKind() != clang::TemplateArgument::Type) {
      return {};
    }
    return spec->getTemplateArgs()[0].getAsType();
  }

  // Those of a function or of an object with one that isn't a template.
  llvm::ArrayRef<clang::QualType>
  GetParametersOfCallable(clang::QualType type) const {
    type = type.getNonReferenceType();
    if (type->isPointerType()) {
      type = type->getPointeeType();
    } else if (auto *record = type->getAsCXXRecordDecl()) {
      if (!record->hasDefinition()) {
        return {};
      }
      auto found = record->lookup(
          ctx_.DeclarationNames.getCXXOperatorName(clang::OO_Call));
      auto *method = found.isSingleResult()
                         ? llvm::dyn_cast<clang::CXXMethodDecl>(found.front())
                         : nullptr;
      if (!method) {
        return {};
      }
      type = method->getType();
    }
    auto *function = type->getAs<clang::FunctionProtoType>();
    return function ? function->getParamTypes()
                    : llvm::ArrayRef<clang::QualType>();
  }

  // Whether a function that has no rule is one of the streams. The assignment
  // of a stream that is moved needs none.
  static bool UsesStream(const clang::FunctionDecl *callee) {
    if (auto *method = llvm::dyn_cast<clang::CXXMethodDecl>(callee)) {
      return IsStreamClass(method->getParent()) &&
             !method->isMoveAssignmentOperator();
    }
    return llvm::any_of(callee->parameters(), [](const auto *param) {
      auto *record =
          param->getType().getNonReferenceType()->getAsCXXRecordDecl();
      return record && IsStreamClass(record);
    });
  }

  // Whether type is a class whose operator* returns an object, not a reference
  // to one, as that of an iterator to values that are computed, or a reference
  // to an object that converts itself to an element of the container.
  static bool IsIteratorToValues(clang::QualType type,
                                 const clang::CXXRecordDecl *container) {
    type = type.getNonReferenceType();
    if (type->isPointerType()) {
      return IsConstOfOverloaded(type->getPointeeType(), container);
    }
    auto *record = type->getAsCXXRecordDecl();
    if (!record || !record->hasDefinition()) {
      return false;
    }
    return llvm::any_of(record->methods(), [&](const auto *method) {
      return method->getOverloadedOperator() == clang::OO_Star &&
             method->getNumParams() == 0 &&
             (!method->getReturnType()->isReferenceType() ||
              ConvertsToElement(method->getReturnType(), container));
    });
  }

  static const clang::CXXRecordDecl *
  GetElementClass(const clang::CXXRecordDecl *container) {
    auto *specialization =
        llvm::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
            container);
    if (!specialization || specialization->getTemplateArgs().size() == 0) {
      return nullptr;
    }
    const auto &element = specialization->getTemplateArgs()[0];
    return element.getKind() == clang::TemplateArgument::Type &&
                   !element.getAsType()->isDependentType()
               ? element.getAsType()->getAsCXXRecordDecl()
               : nullptr;
  }

  // Whether the elements of the container have a constructor that takes an
  // object that isn't const, and the type is const: the rules in the refcount
  // model don't distinguish pointers to these.
  static bool IsConstOfOverloaded(clang::QualType type,
                                  const clang::CXXRecordDecl *container) {
    auto *object = type->getAsCXXRecordDecl();
    auto *element = GetElementClass(container);
    if (!type.isConstQualified() || !object || !element ||
        !element->hasDefinition() || declaresSameEntity(element, object)) {
      return false;
    }
    return llvm::any_of(element->ctors(), [&](const auto *ctor) {
      if (ctor->getNumParams() == 0) {
        return false;
      }
      auto param = ctor->getParamDecl(0)->getType();
      return param->isLValueReferenceType() &&
             !param->getPointeeType().isConstQualified() &&
             declaresSameEntity(param->getPointeeType()->getAsCXXRecordDecl(),
                                object);
    });
  }

  static bool ConvertsToElement(clang::QualType type,
                                const clang::CXXRecordDecl *container) {
    auto *object = type.getNonReferenceType()->getAsCXXRecordDecl();
    auto *specialization =
        llvm::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
            container);
    if (!object || !object->hasDefinition() || !specialization ||
        specialization->getTemplateArgs().size() == 0) {
      return false;
    }
    const auto &element = specialization->getTemplateArgs()[0];
    if (element.getKind() != clang::TemplateArgument::Type ||
        element.getAsType()->isDependentType()) {
      return false;
    }
    auto *element_class = element.getAsType()->getAsCXXRecordDecl();
    return element_class != object &&
           (!object->getVisibleConversionFunctions().empty() ||
            IsStdDecl(element_class, "reference_wrapper"));
  }

  // The call of a function of the library in place of the call of callee, if it
  // has the same parameters, after the object.
  clang::Expr *BuildCall(llvm::StringRef name, clang::Expr *expr,
                         const clang::FunctionDecl *callee,
                         llvm::ArrayRef<clang::Expr *> args) {
    bool method_of_class = llvm::isa<clang::CXXMethodDecl>(callee);
    auto loc = expr->getExprLoc();
    clang::EnterExpressionEvaluationContext context(
        sema_, clang::Sema::ExpressionEvaluationContext::PotentiallyEvaluated);
    clang::Sema::SFINAETrap trap(sema_);
    llvm::SmallVector<clang::Expr *> call_args;
    for (auto *arg : args) {
      if (llvm::isa<clang::CXXDefaultArgExpr>(arg)) {
        break;
      }
      // A temporary is materialized for the parameter.
      if (auto *temporary =
              llvm::dyn_cast<clang::MaterializeTemporaryExpr>(arg)) {
        arg = temporary->getSubExpr();
      }
      if (call_args.empty() && arg->getType()->isPointerType() &&
          llvm::isa<clang::CXXMemberCallExpr>(expr)) {
        auto object = sema_.CreateBuiltinUnaryOp(loc, clang::UO_Deref, arg);
        if (object.isInvalid()) {
          return nullptr;
        }
        arg = object.get();
      }
      // The semantic analysis of the call may change the type of a cast, which
      // the expression still has if it isn't redirected.
      if (auto *cast = llvm::dyn_cast<clang::ImplicitCastExpr>(arg)) {
        arg = clang::ImplicitCastExpr::Create(
            ctx_, cast->getType(), cast->getCastKind(), cast->getSubExpr(),
            /*BasePath=*/nullptr, cast->getValueKind(), cast->getFPFeatures());
      }
      call_args.push_back(arg);
    }
    clang::UnresolvedSet<8> functions;
    auto &ident = ctx_.Idents.get(name);
    for (auto *found : library_->lookup(&ident)) {
      functions.addDecl(found);
    }
    clang::DeclarationNameInfo name_info(&ident, loc);
    clang::ExprResult ref;
    auto *method = llvm::dyn_cast<clang::CXXMethodDecl>(callee);
    auto *spec = method && (method->isStatic() ||
                            llvm::isa<clang::CXXConstructorDecl>(method))
                     ? llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(
                           method->getParent())
                     : nullptr;
    if (!spec && llvm::isa<clang::CXXConstructorDecl>(callee)) {
      return nullptr;
    }
    if (spec) {
      // The type of the object can't be inferred from the arguments.
      clang::TemplateArgumentListInfo template_args(loc, loc);
      for (const auto &arg : spec->getTemplateArgs().asArray()) {
        if (arg.getKind() == clang::TemplateArgument::Pack) {
          return nullptr;
        }
        template_args.addArgument(sema_.getTrivialTemplateArgumentLoc(
            arg,
            arg.getKind() == clang::TemplateArgument::Integral
                ? arg.getIntegralType()
                : clang::QualType(),
            loc));
      }
      clang::LookupResult result(sema_, name_info,
                                 clang::Sema::LookupOrdinaryName);
      for (auto *found : functions) {
        result.addDecl(found);
      }
      result.resolveKind();
      ref = sema_.BuildTemplateIdExpr(clang::CXXScopeSpec(), loc, result,
                                      /*RequiresADL=*/false, &template_args);
    } else {
      ref = sema_.CreateUnresolvedLookupExpr(
          /*NamingClass=*/nullptr, clang::NestedNameSpecifierLoc(), name_info,
          functions, /*PerformADL=*/false);
    }
    if (ref.isInvalid()) {
      return nullptr;
    }
    auto call =
        sema_.BuildCallExpr(/*S=*/nullptr, ref.get(), loc, call_args, loc);
    if (call.isInvalid() || trap.hasErrorOccurred() ||
        !ctx_.hasSameUnqualifiedType(call.get()->getType(), expr->getType()) ||
        call.get()->getValueKind() != expr->getValueKind()) {
      return nullptr;
    }
    auto *definition = llvm::cast<clang::CallExpr>(call.get()->IgnoreImplicit())
                           ->getDirectCallee();
    auto params =
        llvm::ArrayRef(definition->param_begin(), definition->getNumParams());
    // That of a function that isn't a template has the same type for all
    // template arguments.
    if (auto *tmpl = definition->getPrimaryTemplate();
        !callee->getPrimaryTemplate() && !method_of_class &&
        // Nor is a friend of a class template.
        !callee->getInstantiatedFromMemberFunction() &&
        (!tmpl || tmpl->getTemplatedDecl()->getType()->isDependentType())) {
      return nullptr;
    }
    if (params.size() < callee->getNumParams() ||
        !llvm::equal(
            params.take_back(callee->getNumParams()), callee->parameters(),
            [&](const auto *param, const auto *other) {
              return ctx_.hasSameType(param->getType(), other->getType());
            })) {
      return nullptr;
    }
    redirected_ = true;
    // The type may have been known by another name, for which the other
    // operands are.
    if (call.get()->getType() != expr->getType() && expr->isPRValue() &&
        expr->getType()->isIntegerType()) {
      // Not an implicit cast, which the conversions to other names ignore.
      return clang::CStyleCastExpr::Create(
          ctx_, expr->getType(), clang::VK_PRValue, clang::CK_IntegralCast,
          call.get(), /*BasePath=*/nullptr, clang::FPOptionsOverride(),
          ctx_.getTrivialTypeSourceInfo(expr->getType(), loc), loc, loc);
    }
    return call.get();
  }

  // Whether a function constructs a pair from the values of its members, some
  // of which are objects that can't be moved to it, as a rule does.
  static bool IsPairOfClasses(const clang::FunctionDecl *callee) {
    auto *constructor = llvm::dyn_cast<clang::CXXConstructorDecl>(callee);
    return constructor && constructor->getNumParams() > 1 &&
           (HasClassInPair(constructor->getParent()) ||
            ConvertsClassToMember(constructor));
  }

  // Whether a member is made from another class of the library, as a
  // std::string from a std::string_view, which may need a function of it.
  static bool ConvertsClassToMember(const clang::CXXConstructorDecl *callee) {
    auto *pair = llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(
        callee->getParent());
    if (!pair || !pair->isInStdNamespace() || pair->getName() != "pair" ||
        callee->getNumParams() != 2) {
      return false;
    }
    for (unsigned i = 0; i < 2; ++i) {
      auto *from = callee->getParamDecl(i)
                       ->getType()
                       .getNonReferenceType()
                       ->getAsCXXRecordDecl();
      auto *to = pair->getTemplateArgs()[i].getAsType()->getAsCXXRecordDecl();
      if (from && to && from->isInStdNamespace() && to->isInStdNamespace() &&
          !declaresSameEntity(from, to)) {
        return true;
      }
    }
    return false;
  }

  static bool HasClassInPair(const clang::CXXRecordDecl *record) {
    auto *pair =
        llvm::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(record);
    if (!pair || !pair->isInStdNamespace() || pair->getName() != "pair") {
      return false;
    }
    return llvm::any_of(pair->getTemplateArgs().asArray(), [](const auto &arg) {
      auto type = arg.getAsType();
      auto *member = type->getAsCXXRecordDecl();
      return member && (HasClassInPair(member) ||
                        (IsUserDefinedDecl(member) && UsesReturnSlot(type)));
    });
  }

  // The rules of std::make_pair are for the arguments that don't decay, and
  // aren't constants, the first of which is an rvalue.
  static bool NeedsLibraryPair(const clang::CallExpr *call) {
    if (call->getArg(0)->isLValue() ||
        HasClassInPair(call->getType()->getAsCXXRecordDecl())) {
      return true;
    }
    return llvm::any_of(call->arguments(), [](const clang::Expr *arg) {
      return arg->getType()->isArrayType() ||
             arg->getType()->isFunctionType() ||
             (arg->isLValue() && arg->getType().isConstQualified());
    });
  }

  // Whether the arguments of another template are of the kinds that params are.
  static bool TakesArguments(const clang::TemplateParameterList &params,
                             const clang::TemplateArgumentList &args) {
    return params.size() == args.size() &&
           llvm::all_of(
               llvm::zip_equal(params, args.asArray()), [](const auto &pair) {
                 const auto &[param, arg] = pair;
                 using Argument = clang::TemplateArgument;
                 if (param->isTemplateParameterPack() ||
                     arg.getKind() == Argument::Pack) {
                   return param->isTemplateParameterPack() &&
                          arg.getKind() == Argument::Pack;
                 }
                 return clang::isa<clang::TemplateTypeParmDecl>(param) ==
                        (arg.getKind() == Argument::Type);
               });
  }

  // The function of the library with the template arguments and the type of a
  // specialization of a standard algorithm.
  clang::FunctionDecl *GetDefinition(llvm::StringRef name,
                                     const clang::FunctionDecl *callee,
                                     clang::SourceLocation loc) {
    auto *args = callee->getTemplateSpecializationArgs();
    for (auto *found : library_->lookup(&ctx_.Idents.get(name))) {
      auto *tmpl = llvm::dyn_cast<clang::FunctionTemplateDecl>(found);
      if (!tmpl || !TakesArguments(*tmpl->getTemplateParameters(), *args)) {
        continue;
      }
      auto params = tmpl->getTemplatedDecl()->parameters();
      bool has_pack = !params.empty() && params.back()->isParameterPack();
      if (!has_pack && params.size() != callee->getNumParams()) {
        continue;
      }
      clang::Sema::SFINAETrap trap(sema_);
      auto *definition = sema_.InstantiateFunctionDeclaration(tmpl, args, loc);
      if (definition && definition->getReturnType()->isUndeducedType()) {
        sema_.DeduceReturnType(definition, loc);
      }
      if (!definition || trap.hasErrorOccurred() ||
          !ctx_.hasSameFunctionTypeIgnoringExceptionSpec(definition->getType(),
                                                         callee->getType())) {
        continue;
      }
      sema_.InstantiateFunctionDefinition(loc, definition, /*Recursive=*/true,
                                          /*DefinitionRequired=*/true);
      return definition;
    }
    return nullptr;
  }

  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  clang::NamespaceDecl *library_ = nullptr;
  const std::set<size_t> &loaded_files_;
  const std::vector<const clang::FunctionDecl *> &requirements_;
  std::set<size_t> needed_files_;
  bool redirected_ = false;
  // The name of the function of kThrowing that is traversed, if any.
  llvm::StringRef throwing_;
  bool rules_loaded_ = false;
  // The operators of the rewritten expressions that have a rule.
  llvm::DenseSet<const clang::Expr *> kept_;
  // The functions that pointers to library functions point to.
  llvm::DenseMap<const clang::FunctionDecl *, clang::FunctionDecl *> wrappers_;
};
} // namespace

bool PragmaHandler::EnterLibraryFiles(clang::Preprocessor &PP,
                                      clang::SourceLocation loc,
                                      const std::set<size_t> &files) {
  std::string includes, definitions;
  for (auto i : files) {
    // One may lack a function that is only for another version of C++.
    if (!library_files_.insert(i).second) {
      continue;
    }
    includes += LibraryFiles()[i].includes;
    // A function has the same line in each translation unit, by which it is
    // translated only once.
    definitions += std::format("#line {}\n{}", i * kLinesOfLibraryFile + 1,
                               LibraryFiles()[i].definitions);
  }
  if (definitions.empty()) {
    return false;
  }
  auto text = std::format(
      "{}namespace {} {{\n{}{}}}\n#pragma {}\n", includes, kLibraryNamespace,
      HideGlobalOperators(kLibraryNamespace, PP.getLangOpts()), definitions,
      kPragmaName);
  auto file = PP.getSourceManager().createFileID(
      llvm::MemoryBuffer::getMemBufferCopy(text, kRuleLibraryBuffer),
      clang::SrcMgr::C_User);
  PP.EnterSourceFile(file, nullptr, loc);
  return true;
}

// Checks the traits and concepts that are attributes of the translated classes.
// This instantiates the functions that they use, whose code needs rules, too.
class TraitInstantiator : public ProgramVisitor<TraitInstantiator> {
public:
  explicit TraitInstantiator(clang::Sema &sema)
      : sema_(sema), uses_(sema.getASTContext()) {}

  void Run() {
    auto &ctx = sema_.getASTContext();
    TraverseDecl(ctx.getTranslationUnitDecl());
    for (auto *record : records_) {
      auto type = ctx.getCanonicalTagType(record);
      if (!CopyInstantiatesClass(record)) {
        EvaluateTypeTrait(sema_, clang::TT_IsNothrowConstructible,
                          {type, ctx.getRValueReferenceType(type)});
        EvaluateTypeTrait(sema_, clang::TT_IsConstructible,
                          {type, ctx.getLValueReferenceType(type.withConst())});
      }
      SatisfiesStdConcept(sema_, "three_way_comparable", {type});
    }
    sema_.PerformPendingInstantiations();
  }

  bool TraverseDecl(clang::Decl *decl) {
    // A class template that is declared in one may be specialized elsewhere.
    if (decl && decl->getAsFunction() && IsInSystemHeader(decl)) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitCXXRecordDecl(clang::CXXRecordDecl *record) {
    if (record->isThisDeclarationADefinition() && !IsInSystemHeader(record) &&
        !record->isDependentContext() && !record->isInvalidDecl() &&
        !record->isLambda() && !uses_.IsUnused(record)) {
      records_.push_back(record);
    }
    return true;
  }

private:
  bool IsInSystemHeader(const clang::Decl *decl) const {
    return sema_.getSourceManager().isInSystemHeader(decl->getLocation());
  }

  // Whether the choice of the constructor that copies an object instantiates a
  // class that the program doesn't, which may not compile. Those of std do.
  static bool CopyInstantiatesClass(const clang::CXXRecordDecl *record) {
    if (!record || !record->hasDefinition()) {
      return false;
    }
    for (auto *ctor : record->ctors()) {
      if (ctor->getNumParams() == 0 || ctor->getMinRequiredArguments() > 1) {
        continue;
      }
      auto *param = ctor->getParamDecl(0)
                        ->getType()
                        .getNonReferenceType()
                        ->getAsCXXRecordDecl();
      if (clang::isa_and_nonnull<clang::ClassTemplateSpecializationDecl>(
              param) &&
          !param->isInStdNamespace() && !param->hasDefinition()) {
        return true;
      }
    }
    auto instantiates = [](clang::QualType type) {
      return CopyInstantiatesClass(
          type->getBaseElementTypeUnsafe()->getAsCXXRecordDecl());
    };
    return llvm::any_of(record->bases(),
                        [&](const clang::CXXBaseSpecifier &base) {
                          return instantiates(base.getType());
                        }) ||
           llvm::any_of(record->fields(), [&](const clang::FieldDecl *field) {
             return instantiates(field->getType());
           });
  }

  clang::Sema &sema_;
  LibraryUses uses_;
  std::vector<clang::CXXRecordDecl *> records_;
};

// Whether the C standard reserves the names of the functions of the header, so
// that no other file of the program can define them.
bool IsStandardHeader(llvm::StringRef header) {
  return llvm::StringSwitch<bool>(header)
      .Cases({"complex.h", "ctype.h", "fenv.h", "inttypes.h", "math.h",
              "setjmp.h", "signal.h", "stdio.h", "stdlib.h", "string.h",
              "time.h", "wchar.h", "wctype.h"},
             true)
      .Default(false);
}

// The header of a function of the C standard library that isn't a builtin of
// the compiler, or empty.
llvm::StringRef GetStandardHeader(llvm::StringRef function) {
  return llvm::StringSwitch<llvm::StringRef>(function)
      .Cases({"atexit",   "atof",     "atoi",          "atol",     "atoll",
              "bsearch",  "div",      "getenv",        "ldiv",     "lldiv",
              "mblen",    "mbstowcs", "mbtowc",        "qsort",    "quick_exit",
              "rand",     "srand",    "strtod",        "strtof",   "strtol",
              "strtold",  "strtoll",  "strtoul",       "strtoull", "system",
              "wcstombs", "wctomb",   "at_quick_exit", "abort",    "exit",
              "_Exit",    "abs",      "labs",          "llabs",    "malloc",
              "calloc",   "realloc",  "free"},
             "stdlib.h")
      .Cases({"_exit", "close", "fork", "getpid", "read", "sleep", "unlink",
              "usleep", "write"},
             "unistd.h")
      .Cases({"clearerr", "fclose", "feof",    "ferror",  "fflush",  "fgetc",
              "fgetpos",  "fgets",  "fopen",   "fputc",   "fputs",   "fread",
              "freopen",  "fseek",  "fsetpos", "ftell",   "getc",    "getchar",
              "gets",     "perror", "putc",    "putchar", "puts",    "remove",
              "rename",   "rewind", "setbuf",  "setvbuf", "tmpfile", "tmpnam",
              "ungetc"},
             "stdio.h")
      .Cases({"asctime", "clock", "ctime", "difftime", "gmtime", "localtime",
              "mktime", "strftime", "time", "timespec_get"},
             "time.h")
      .Cases({"strcoll", "strerror"}, "string.h")
      .Cases({"raise", "signal"}, "signal.h")
      .Default("");
}

namespace {
// Makes the calls of builtins that stand for functions of the C library, like
// __builtin_strlen, calls of these functions, which have the rules, and
// replaces the generic selections by the expressions they select.
class BuiltinRedirector : public ProgramVisitor<BuiltinRedirector> {
public:
  explicit BuiltinRedirector(clang::Sema &sema) : sema_(sema) {}

  // The headers of the functions that aren't declared.
  const std::set<std::string> &NeededHeaders() const { return headers_; }

  // Whether a C++ program has its own definition of a type that C++ headers
  // define in the same way.
  static bool IsStandardType(const clang::NamedDecl *decl) {
    return decl->getASTContext().getLangOpts().CPlusPlus &&
           llvm::isa<clang::TypedefNameDecl>(decl) &&
           llvm::is_contained({"size_t", "ptrdiff_t", "nullptr_t"},
                              decl->getName());
  }

  // The names of the program that the headers could declare as something else.
  std::set<llvm::StringRef> HiddenNames() const {
    std::set<llvm::StringRef> names, kept;
    for (auto *decl : sema_.Context.getTranslationUnitDecl()->decls()) {
      auto *named = llvm::dyn_cast<clang::NamedDecl>(decl);
      if (!named || !named->getIdentifier() ||
          llvm::isa<clang::NamespaceDecl>(named) || IsStandardType(named) ||
          // Defined outside of its namespace or class.
          !named->getDeclContext()->getRedeclContext()->isTranslationUnit()) {
        continue;
      }
      auto *function = llvm::dyn_cast<clang::FunctionDecl>(named);
      bool is_library_function =
          function && !function->isDefined() && function->isReferenced();
      (is_library_function || named->isImplicit() ||
               sema_.SourceMgr.isInSystemHeader(named->getLocation()) ||
               IsInLibraryHeader(named)
           ? kept
           : names)
          .insert(named->getName());
    }
    std::erase_if(names, [&](auto name) { return kept.contains(name); });
    return names;
  }

  bool TraverseDecl(clang::Decl *decl) {
    if (decl &&
        !llvm::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(decl) &&
        sema_.SourceMgr.isInSystemHeader(decl->getLocation())) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitStmt(clang::Stmt *stmt) {
    for (auto &child : stmt->children()) {
      if (auto *selected = GetSelected(child)) {
        child = selected;
      }
      if (auto *variable = GetVariable(child)) {
        child = variable;
      }
    }
    return true;
  }

  bool TraverseVarDecl(clang::VarDecl *decl) {
    if (auto *selected = GetSelected(decl->getInit())) {
      *decl->getInitAddress() = selected;
    }
    return RecursiveASTVisitor::TraverseVarDecl(decl);
  }

  // The program may declare a function of the C library itself.
  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    auto *function = llvm::dyn_cast<clang::FunctionDecl>(expr->getDecl());
    if (!function || !function->getIdentifier() || !function->isExternC() ||
        function->isDefined() ||
        llvm::any_of(function->redecls(), [&](auto *redecl) {
          return sema_.SourceMgr.isInSystemHeader(redecl->getLocation());
        })) {
      return true;
    }
    auto &builtins = sema_.Context.BuiltinInfo;
    llvm::StringRef header = GetStandardHeader(function->getName());
    if (auto id = function->getBuiltinID();
        id && builtins.isPredefinedLibFunction(id)) {
      if (llvm::StringRef name = builtins.getHeaderName(id);
          IsStandardHeader(name)) {
        header = name;
      }
    }
    if (!header.empty()) {
      headers_.insert(header.str());
    }
    return true;
  }

  bool VisitCallExpr(clang::CallExpr *expr) {
    auto *callee = expr->getDirectCallee();
    if (!callee || !callee->getBuiltinID() || !callee->getIdentifier()) {
      return true;
    }
    auto name = callee->getName();
    if (!name.consume_front("__builtin_")) {
      return true;
    }
    auto &ctx = sema_.Context;
    if (name == "operator_new" || name == "operator_delete") {
      SetAllocationFunction(expr, name == "operator_new" ? clang::OO_New
                                                         : clang::OO_Delete);
      return true;
    }
    auto &identifier = ctx.Idents.get(name);
    auto id = identifier.getBuiltinID();
    if (!id || !ctx.BuiltinInfo.isPredefinedLibFunction(id) ||
        ctx.BuiltinInfo.isInStdNamespace(id) ||
        ctx.BuiltinInfo.hasCustomTypechecking(id)) {
      return true;
    }
    auto loc = expr->getCallee()->getExprLoc();
    auto *function = GetFunction(identifier, id);
    if (!function) {
      if (auto *header = ctx.BuiltinInfo.getHeaderName(id)) {
        headers_.insert(header);
      }
      return true;
    }
    auto *ref = clang::DeclRefExpr::Create(
        ctx, clang::NestedNameSpecifierLoc(), clang::SourceLocation(), function,
        /*RefersToEnclosingVariableOrCapture=*/false, loc, function->getType(),
        clang::VK_LValue);
    expr->setCallee(clang::ImplicitCastExpr::Create(
        ctx, ctx.getPointerType(function->getType()),
        clang::CK_FunctionToPointerDecay, ref, nullptr, clang::VK_PRValue,
        clang::FPOptionsOverride()));
    return true;
  }

private:
  // Makes a call of __builtin_operator_new or __builtin_operator_delete call
  // the function that it stands for.
  void SetAllocationFunction(clang::CallExpr *expr,
                             clang::OverloadedOperatorKind op) {
    auto &ctx = sema_.Context;
    for (auto *decl : ctx.getTranslationUnitDecl()->lookup(
             ctx.DeclarationNames.getCXXOperatorName(op))) {
      auto *function = llvm::dyn_cast<clang::FunctionDecl>(decl);
      if (!function || function->getNumParams() != expr->getNumArgs() ||
          !llvm::equal(function->parameters(), expr->arguments(),
                       [&](const auto *param, const clang::Expr *arg) {
                         return ctx.hasSameUnqualifiedType(
                             param->getType().getNonReferenceType(),
                             arg->getType());
                       })) {
        continue;
      }
      auto loc = expr->getCallee()->getExprLoc();
      auto *ref = clang::DeclRefExpr::Create(
          ctx, clang::NestedNameSpecifierLoc(), clang::SourceLocation(),
          function, /*RefersToEnclosingVariableOrCapture=*/false, loc,
          function->getType(), clang::VK_LValue);
      expr->setCallee(clang::ImplicitCastExpr::Create(
          ctx, ctx.getPointerType(function->getType()),
          clang::CK_FunctionToPointerDecay, ref, nullptr, clang::VK_PRValue,
          clang::FPOptionsOverride()));
      return;
    }
  }

  // The expression that stmt stands for, or null.
  static clang::Expr *GetSelected(clang::Stmt *stmt) {
    clang::Expr *selected = nullptr;
    while (stmt) {
      clang::Expr *next = nullptr;
      if (auto *generic = llvm::dyn_cast<clang::GenericSelectionExpr>(stmt);
          generic && !generic->isResultDependent()) {
        next = generic->getResultExpr();
      } else if (auto *choose = llvm::dyn_cast<clang::ChooseExpr>(stmt);
                 choose && !choose->isConditionDependent()) {
        next = choose->getChosenSubExpr();
      }
      if (!next) {
        break;
      }
      stmt = selected = next;
    }
    return selected;
  }

  // What the function cpp2rust_x of the compat headers returns a pointer to, if
  // stmt is a use of the variable x of the C library, like optind.
  clang::Expr *GetVariable(clang::Stmt *stmt) {
    auto *ref = llvm::dyn_cast_or_null<clang::DeclRefExpr>(stmt);
    auto *var = ref ? llvm::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
    if (!var || !var->getIdentifier() || !var->hasExternalStorage() ||
        var->hasDefinition()) {
      return nullptr;
    }
    // POSIX has the program declare environ itself.
    bool is_environment = var->isExternC() && var->getName() == "environ" &&
                          var->getType()->isPointerType();
    if (!is_environment &&
        !sema_.SourceMgr.isInSystemHeader(var->getLocation())) {
      return nullptr;
    }
    auto &ctx = sema_.Context;
    // glibc also has the names with two underscores.
    auto plain = var->getName();
    plain.consume_front("__");
    auto &name = ctx.Idents.get("cpp2rust_" + plain.str());
    for (auto *decl : ctx.getTranslationUnitDecl()->lookup(&name)) {
      auto *function = llvm::dyn_cast<clang::FunctionDecl>(decl);
      if (!function) {
        continue;
      }
      auto loc = ref->getLocation();
      auto *callee = sema_.BuildDeclRefExpr(function, function->getType(),
                                            clang::VK_LValue, loc);
      auto call = sema_.BuildCallExpr(nullptr, callee, loc, {}, loc);
      auto place =
          sema_.BuildUnaryOp(nullptr, loc, clang::UO_Deref, call.get());
      return sema_.ActOnParenExpr(loc, loc, place.get()).get();
    }
    static const llvm::StringSet<> variables = {"daylight",
                                                "in6addr_any",
                                                "in6addr_loopback",
                                                "libc_single_threaded",
                                                "program_invocation_name",
                                                "program_invocation_short_name",
                                                "signgam",
                                                "timezone",
                                                "tzname"};
    if (plain == "environ") {
      headers_.insert("unistd.h");
    } else if (variables.contains(plain)) {
      headers_.insert("cpp2rust_variables.h");
    }
    return nullptr;
  }

  clang::FunctionDecl *GetFunction(clang::IdentifierInfo &identifier,
                                   unsigned id) {
    auto &ctx = sema_.Context;
    for (auto *decl : ctx.getTranslationUnitDecl()->lookup(&identifier)) {
      if (auto *function = llvm::dyn_cast<clang::FunctionDecl>(decl);
          function && function->getBuiltinID() == id) {
        return function;
      }
    }
    return nullptr;
  }

  clang::Sema &sema_;
  std::set<std::string> headers_;
};
} // namespace

// The macros of the program that the headers and the rules could use by
// mistake. Those that start with an underscore are for the headers.
std::string UndefineMacros(const clang::Preprocessor &PP) {
  const auto &src_mgr = PP.getSourceManager();
  std::set<std::string> names;
  for (const auto &macro : PP.macros()) {
    auto *info = PP.getMacroInfo(macro.first);
    if (!info || info->isBuiltinMacro() ||
        macro.first->getName().starts_with("_")) {
      continue;
    }
    auto loc = info->getDefinitionLoc();
    if (loc.isValid() && !src_mgr.isInSystemHeader(loc) &&
        !IsInLibraryHeader(src_mgr, loc) &&
        !src_mgr.isWrittenInBuiltinFile(loc) &&
        !src_mgr.isWrittenInCommandLineFile(loc)) {
      names.insert(macro.first->getName().str());
    }
  }
  std::string text = "\n";
  for (const auto &name : names) {
    text += std::format("#undef {}\n", name);
  }
  // A C++ program may declare functions of the C library without the exception
  // specification that the headers have.
  if (PP.getLangOpts().CPlusPlus) {
    text += "#include <sys/cdefs.h>\n"
            "#undef __THROW\n#define __THROW\n"
            "#undef __THROWNL\n#define __THROWNL\n"
            "#undef __NTH\n#define __NTH(fct) fct\n"
            "#undef __NTHNL\n#define __NTHNL(fct) fct\n";
  }
  return text;
}

void PragmaHandler::HandlePragma(clang::Preprocessor &PP,
                                 clang::PragmaIntroducer introducer,
                                 clang::Token &tok) {
  auto &ctx = CI_.getASTContext();
  auto &src_mgr = ctx.getSourceManager();
  auto file = src_mgr.getFileID(tok.getLocation());
  while (tok.isNot(clang::tok::eod)) {
    PP.Lex(tok);
  }
  // The program isn't translated.
  if (CI_.getDiagnostics().hasUncompilableErrorOccurred()) {
    return;
  }
  // The pragma is at the end of the file, which may include itself.
  if (file != src_mgr.getMainFileID() &&
      src_mgr.getFileEntryForID(file) ==
          src_mgr.getFileEntryForID(src_mgr.getMainFileID())) {
    return;
  }

  auto &sema = CI_.getSema();
  sema.DefineUsedVTables();
  sema.PerformPendingInstantiations();
  if (keys_.empty()) {
    CollectStreamUses(ctx);
  }
  if (NeedsStreamLibrary()) {
    return;
  }
  BuiltinRedirector builtins(sema);
  builtins.TraverseDecl(ctx.getTranslationUnitDecl());
  if (!builtins.NeededHeaders().empty() && !builtin_headers_included_) {
    builtin_headers_included_ = true;
    std::string includes = UndefineMacros(PP);
    auto hidden = builtins.HiddenNames();
    for (auto name : hidden) {
      includes +=
          std::format("#define {0} __cpp2rust_hidden_{0}\n", name.str());
    }
    // The names of C++ headers are in namespaces.
    auto include = [&](bool is_c) {
      for (const auto &header : builtins.NeededHeaders()) {
        if (header.ends_with(".h") == is_c) {
          // <complex.h> doesn't declare them in C++.
          includes +=
              std::format("#include <{}>\n",
                          header == "complex.h" && ctx.getLangOpts().CPlusPlus
                              ? "bits/cpp2rust_c_complex.h"
                              : header);
        }
      }
    };
    include(/*is_c=*/true);
    for (auto name : hidden) {
      includes += std::format("#undef {}\n", name.str());
    }
    include(/*is_c=*/false);
    includes += std::format("#pragma {}\n", kPragmaName);
    log() << "headers for builtins:\n" << includes;
    PP.EnterSourceFile(
        src_mgr.createFileID(llvm::MemoryBuffer::getMemBufferCopy(
                                 includes, "<cpp2rust-builtins>"),
                             clang::SrcMgr::C_System),
        nullptr, tok.getLocation());
    return;
  }
  if (ctx.getLangOpts().CPlusPlus14) {
    TraitInstantiator(sema).Run();
  }
  ResolveFunctionAliases(ctx);

  if (ctx.getLangOpts().CPlusPlus) {
    LibraryRedirector redirector(sema, library_files_, instantiations_);
    redirector.Run(/*rules_loaded=*/false);
    if (EnterLibraryFiles(PP, tok.getLocation(), redirector.NeededFiles())) {
      return;
    }
  }

  std::unordered_set<std::string> keys;
  std::vector<RuleUse> uses;
  RuleUsageCollector collector(sema, keys, uses);
  collector.AddBuiltinTypes();
  collector.TraverseDecl(ctx.getTranslationUnitDecl());

  bool is_cxx = ctx.getLangOpts().CPlusPlus;
  auto instantiated = instantiations_.size();
  if (is_cxx && !loaded_rules_.empty()) {
    RuleRegistry::Load(sema, model_);
    RequirementInstantiator instantiator(sema, instantiated_, instantiations_,
                                         impls_, iterator_references_);
    size_t traversed = 0;
    for (size_t i = 0;; ++i) {
      for (; traversed < instantiations_.size(); ++traversed) {
        collector.TraverseStmt(
            const_cast<clang::Stmt *>(instantiations_[traversed]->getBody()));
      }
      if (i == uses.size()) {
        break;
      }
      auto next = uses[i];
      std::visit([&](auto use) { instantiator.Instantiate(use); }, next);
    }
    instantiator.Finish();
  }

  keys_.insert(keys.begin(), keys.end());
  auto text = BuildRulesEpilogue(keys_, ctx.getLangOpts(), model_,
                                 loaded_rules_, loaded_requirements_);
  if (!text.empty()) {
    text.insert(0, UndefineMacros(PP));
  }
  if (text.empty() && instantiations_.size() == instantiated) {
    if (!is_cxx) {
      RuleRegistry::Load(sema, model_);
    }
    LibraryRedirector redirector(sema, library_files_, instantiations_);
    bool redirected = redirector.Run(/*rules_loaded=*/true);
    if (EnterLibraryFiles(PP, tok.getLocation(), redirector.NeededFiles())) {
      return;
    }
    if (!redirected || NeedsStreamLibrary()) {
      return;
    }
  }
  // The pragma is handled when the token before it is parsed, which may not be
  // the end of a function, as the body isn't set yet.
  text += std::format("\n;\n#pragma {}\n", kPragmaName);
  log() << "rules loaded for this translation unit:\n" << text;
  auto rules_file = src_mgr.createFileID(
      llvm::MemoryBuffer::getMemBufferCopy(text, kRulesBuffer),
      clang::SrcMgr::C_System);
  PP.EnterSourceFile(rules_file, nullptr, tok.getLocation());
}

} // namespace cpp2rust::RulesLoader
