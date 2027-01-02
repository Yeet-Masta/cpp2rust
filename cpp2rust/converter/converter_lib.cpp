// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/converter_lib.h"

#include <clang/AST/CXXInheritance.h>
#include <clang/AST/DeclFriend.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/AST/ExprCXX.h>
#include <clang/AST/ExprConcepts.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/ParentMapContext.h>
#include <clang/AST/RecordLayout.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/AST/StmtVisitor.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Basic/Version.h>
#include <clang/Lex/Lexer.h>
#include <clang/Sema/Initialization.h>
#include <clang/Sema/Lookup.h>
#include <clang/Sema/Sema.h>
#include <llvm/ADT/SmallPtrSet.h>
#include <llvm/Support/ConvertUTF.h>
#include <llvm/Support/ErrorHandling.h>
#include <llvm/Support/raw_ostream.h>

#include <algorithm>
#include <array>
#include <cctype>
#include <filesystem>
#include <format>
#include <functional>
#include <map>
#include <ranges>
#include <set>
#include <string>
#include <unordered_set>

#include "compiler.h"
#include "converter/allocation.h"
#include "converter/converter.h"
#include "converter/exceptions.h"
#include "converter/foreign_records.h"
#include "converter/lex.h"
#include "converter/library_uses.h"
#include "converter/mapper.h"
#include "converter/program_visitor.h"
#include "converter/rules/decls.h"
#include "converter/rules/registry.h"
#include "converter/symbols.h"
#include "converter/template_objects.h"
#include "translated_headers.h"

// https://doc.rust-lang.org/reference/keywords.html
static const char rust_keywords[][12] = {
    // Strict keywords. C has the others, except those that C++ has.
    "as",
    "async",
    "await",
    "crate",
    "dyn",
    "false",
    "fn",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "self",
    "Self",
    "super",
    "trait",
    "true",
    "type",
    "unsafe",
    "use",
    "where",
    // Reserved keywords
    "abstract",
    "become",
    "box",
    "final",
    "gen",
    "macro",
    "override",
    "priv",
    "try",
    "typeof",
    "unsized",
    "virtual",
    "yield",
    // Weak keywords
    "macro_rules",
    "raw",
    "safe",
    // Standard library keywords
    "vec",
    "Err",
    "None",
    "Ok",
    "Some",
};

namespace cpp2rust {

const clang::FunctionProtoType *GetPrototype(const clang::ASTContext &ctx,
                                             clang::QualType type) {
  if (auto *function = type->getAs<clang::FunctionNoProtoType>()) {
    type = ctx.getFunctionType(function->getReturnType(), {}, {});
  }
  return type->getAs<clang::FunctionProtoType>();
}

const clang::FunctionProtoType *
GetPrototype(const clang::FunctionDecl *function) {
  const auto &ctx = function->getASTContext();
  auto *definition = function->getDefinition();
  if (function->getType()->getAs<clang::FunctionProtoType>() || !definition) {
    return GetPrototype(ctx, function->getType());
  }
  llvm::SmallVector<clang::QualType> types;
  for (auto *param : definition->parameters()) {
    types.push_back(param->getType());
  }
  return ctx.getFunctionType(function->getReturnType(), types, {})
      ->getAs<clang::FunctionProtoType>();
}

bool IsGlobalVar(const clang::VarDecl *decl) {
  return decl->isFileVarDecl() || decl->isStaticLocal() ||
         decl->isLocalExternDecl();
}

bool IsGlobalVar(const clang::Expr *expr) {
  expr = expr->IgnoreImplicit();
  const auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(expr);
  if (!decl_ref) {
    return false;
  }

  if (auto *decl = clang::dyn_cast<clang::VarDecl>(decl_ref->getDecl())) {
    return IsGlobalVar(decl);
  }
  return false;
}

bool IsLibraryConstant(const clang::VarDecl *decl) {
  return decl->isStaticDataMember() && !IsUserDefinedDecl(decl) &&
         !decl->getType()->isDependentType() && decl->getAnyInitializer() &&
         !decl->getAnyInitializer()->isValueDependent() &&
         decl->getType().isConstQualified() &&
         (decl->getType()->isIntegerType() ||
          decl->getType()->isRealFloatingType()) &&
         !decl->getType()->isEnumeralType() && GetLibraryConstantValue(decl);
}

// Before C++17, the definition of a member isn't the declaration that has its
// initializer.
const clang::APValue *GetLibraryConstantValue(const clang::VarDecl *decl) {
  const clang::VarDecl *initialized = nullptr;
  return decl->getAnyInitializer(initialized) ? initialized->evaluateValue()
                                              : nullptr;
}

const clang::ValueDecl *GetBuiltinDecl(const clang::Expr *expr) {
  const auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(expr);
  if (!cast || cast->getCastKind() != clang::CK_BuiltinFnToFnPtr) {
    return nullptr;
  }
  const auto *decl_ref =
      clang::dyn_cast<clang::DeclRefExpr>(cast->getSubExpr());
  return decl_ref ? decl_ref->getDecl()->getAsFunction() : nullptr;
}

bool IsBuiltinConstantP(const clang::Expr *expr) {
  if (const auto *value_decl = GetBuiltinDecl(expr); value_decl) {
    return value_decl->getName() == "__builtin_constant_p";
  }
  return false;
}

bool IsRustConstEvaluableExpr(const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  if (clang::isa<clang::IntegerLiteral, clang::ConceptSpecializationExpr>(
          expr)) {
    return true;
  }
  if (auto *trait = clang::dyn_cast<clang::UnaryExprOrTypeTraitExpr>(expr)) {
    return trait->getKind() == clang::UnaryExprOrTypeTrait::UETT_SizeOf;
  }
  if (auto *unary = clang::dyn_cast<clang::UnaryOperator>(expr)) {
    return unary->getOpcode() == clang::UO_LNot &&
           IsRustConstEvaluableExpr(unary->getSubExpr());
  }
  if (auto *binary = clang::dyn_cast<clang::BinaryOperator>(expr)) {
    return (binary->isEqualityOp() || binary->isRelationalOp()) &&
           IsRustConstEvaluableExpr(binary->getLHS()) &&
           IsRustConstEvaluableExpr(binary->getRHS());
  }
  return false;
}

std::string GetEscapedCharLiteral(char character) {
  switch (character) {
  case '"':
    return "\\\"";
  case '\'':
    return "\\'";
  case '\\':
    return "\\\\";
  case '\n':
    return "\\n";
  case '\r':
    return "\\r";
  case '\t':
    return "\\t";
  case '\0':
    return "\\0";
  }
  auto uc = static_cast<unsigned char>(character);
  if (uc < 0x20 || uc >= 0x7F) {
    return std::format("\\x{:02x}", uc);
  }
  return std::string(1, character);
}

std::string GetAssertMessageAsString(const clang::Expr *expr,
                                     const clang::ASTContext &ctx) {
  auto text = clang::Lexer::getSourceText(
      clang::CharSourceRange::getTokenRange(expr->getSourceRange()),
      ctx.getSourceManager(), ctx.getLangOpts());
  auto start = reinterpret_cast<const llvm::UTF8 *>(text.data());
  bool utf8 = llvm::isLegalUTF8String(&start, start + text.size());
  std::string message = R"(, ")";
  for (char c : text) {
    // Doubled so that assert! does not read them as a format placeholder.
    if (c == '{' || c == '}') {
      message += c;
    }
    // A str holds UTF-8, but the message need not be exact.
    if (static_cast<unsigned char>(c) >= 0x80) {
      message += utf8 ? std::string(1, c) : "\\u{fffd}";
    } else {
      message += GetEscapedCharLiteral(c);
    }
  }
  return message + '"';
}

bool IsComparisonWithNullOp(const clang::BinaryOperator *expr) {
  if (!expr->isComparisonOp()) {
    return false;
  }
  auto rhs = expr->getRHS()->IgnoreParenCasts();
  // C++ nullptr/NULL
  if (clang::isa<clang::CXXNullPtrLiteralExpr>(rhs) ||
      clang::isa<clang::GNUNullExpr>(rhs)) {
    return true;
  }
  // C NULL
  if (auto lit = clang::dyn_cast<clang::IntegerLiteral>(rhs)) {
    return lit->getValue() == 0 &&
           expr->getLHS()->IgnoreParenImpCasts()->getType()->isPointerType();
  }
  return false;
}

bool IsInMainFile(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  const auto loc = src_mgr.getExpansionLoc(decl->getBeginLoc());
  // The library.h files of the rules aren't included by any file, which would
  // make them a part of the main file.
  return src_mgr.isInMainFile(loc) &&
         src_mgr.getBufferName(loc) != kRuleLibraryBuffer;
}

bool IsUnionArrayMember(const clang::Expr *base) {
  if (auto *me =
          clang::dyn_cast<clang::MemberExpr>(base->IgnoreParenImpCasts())) {
    if (auto *fd = clang::dyn_cast<clang::FieldDecl>(me->getMemberDecl())) {
      return fd->getParent()->isUnion() && fd->getType()->isArrayType();
    }
  }
  return false;
}

clang::Expr *SubscriptedArray(clang::Expr *base) {
  while (auto *sub = clang::dyn_cast<clang::ArraySubscriptExpr>(
             base->IgnoreImplicit())) {
    base = sub->getBase();
  }
  return base;
}

// TODO: this will be gone when the AST matcher lands
bool IsStringLiteralExpr(const clang::Expr *expr) {
  const auto *stripped = expr->IgnoreParens()->IgnoreImplicit();
  return clang::isa<clang::StringLiteral>(stripped) ||
         clang::isa<clang::PredefinedExpr>(stripped);
}

bool IsCodeUnitStringLiteral(const clang::StringLiteral *expr) {
  if (expr->getCharByteWidth() != 1) {
    return true;
  }
  // That of a UTF-8 string is unsigned char in C23.
  clang::QualType type(expr->getType()->getArrayElementTypeNoTypeQual(), 0);
  return type->isChar8Type() ||
         type->isSpecificBuiltinType(clang::BuiltinType::UChar);
}

std::string GetNumAsString(llvm::APFloat value) {
  auto format = [&](std::string_view ty, std::string finite) {
    if (value.isNaN()) {
      if (value.isNegative()) {
        return std::format("(-{}::NAN)", ty);
      }
      return std::format("{}::NAN", ty);
    }
    if (value.isInfinity()) {
      return std::format("{}::{}INFINITY", ty,
                         value.isNegative() ? "NEG_" : "");
    }
    return finite;
  };
  switch (llvm::APFloat::SemanticsToEnum(value.getSemantics())) {
  case llvm::APFloat::S_IEEEsingle:
    return format("f32", std::format("{}_f32", value.convertToFloat()));
  case llvm::APFloat::S_x87DoubleExtended: {
    bool loses_info = false;
    value.convert(llvm::APFloat::IEEEdouble(),
                  llvm::APFloat::rmNearestTiesToEven, &loses_info);
  }
    [[fallthrough]];
  case llvm::APFloat::S_IEEEdouble:
    return format("f64", std::format("{}_f64", value.convertToDouble()));
  default:
    assert(false && "unsupported floating-point semantics");
    return {};
  }
}

static bool IsAnonymousUnionObject(const clang::Decl *decl) {
  auto *var = clang::dyn_cast<clang::VarDecl>(decl);
  if (!var) {
    return false;
  }
  auto *record = var->getType()->getAsRecordDecl();
  return record && record->isAnonymousStructOrUnion();
}

bool IsAlignedStorage(const clang::Decl *decl) {
  for (auto *context = decl->getDeclContext(); context->isRecord();
       context = context->getParent()) {
    auto *record =
        clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(context);
    if (record && record->isInStdNamespace() &&
        record->getName() == "aligned_storage") {
      return true;
    }
  }
  return false;
}

bool IsUserDefinedDecl(const clang::Decl *decl) {
  if (IsForeignRecordOrMember(decl) &&
      (!decl->isImplicit() || IsAnonymousUnionObject(decl))) {
    return true;
  }
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  // Look at the definition, if any; otherwise, a declaration in a system
  // header makes the entity a library one.
  auto use_definition = [&](auto *redeclarable, const clang::Decl *definition) {
    if (definition) {
      decl = definition;
      return true;
    }
    return llvm::none_of(redeclarable->redecls(), [&](auto redecl) {
      return src_mgr.isInSystemHeader(redecl->getLocation());
    });
  };
  if (auto fn = llvm::dyn_cast<clang::FunctionDecl>(decl)) {
    // The definition may be in another translation unit.
    if (fn->isReplaceableGlobalAllocationFunction() &&
        IsReplacedAllocationFunction(fn)) {
      return true;
    }
    const clang::FunctionDecl *definition = nullptr;
    fn->isDefined(definition);
    if (!use_definition(fn, definition)) {
      return false;
    }
  } else if (auto var = llvm::dyn_cast<clang::VarDecl>(decl)) {
    if (!use_definition(var, var->getDefinition())) {
      return false;
    }
  } else if (auto tag = llvm::dyn_cast<clang::TagDecl>(decl)) {
    if (!use_definition(tag, tag->getDefinition())) {
      return false;
    }
  }
  if (clang::isa<clang::CXXRecordDecl>(decl) && IsAlignedStorage(decl)) {
    return true;
  }
  auto src_loc = decl->getLocation();
  if (auto *spec =
          clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl);
      spec && (spec->getSpecializationKind() ==
                   clang::TSK_ExplicitInstantiationDeclaration ||
               spec->getSpecializationKind() ==
                   clang::TSK_ExplicitInstantiationDefinition)) {
    src_loc = spec->getSpecializedTemplate()->getLocation();
  }
  return !decl->getBeginLoc().isInvalid() &&
         (!decl->isImplicit() || IsAnonymousUnionObject(decl)) &&
         !src_mgr.isInSystemHeader(src_loc) &&
         !src_mgr.isInSystemMacro(src_loc);
}

static clang::QualType StripPointersAndArrays(clang::QualType type) {
  while (type->isPointerType() || type->isReferenceType() ||
         type->isArrayType()) {
    type = type->isArrayType()
               ? clang::QualType(type->getArrayElementTypeNoTypeQual(), 0)
               : type->getPointeeType();
  }
  return type;
}

static bool
HasLibraryInternalArgument(clang::ASTContext &ctx,
                           llvm::ArrayRef<clang::TemplateArgument> args) {
  return llvm::any_of(args, [&](const clang::TemplateArgument &arg) {
    if (arg.getKind() != clang::TemplateArgument::Type) {
      return false;
    }
    auto tag = StripPointersAndArrays(arg.getAsType().getCanonicalType())
                   ->getAsTagDecl();
    return tag && !IsUserDefinedDecl(tag) &&
           clang::isReservedInAllContexts(tag->isReserved(ctx.getLangOpts()));
  });
}

static bool IsInstantiatedInSystemHeader(clang::ASTContext &ctx,
                                         clang::SourceLocation loc) {
  return loc.isValid() && ctx.getSourceManager().isInSystemHeader(
                              ctx.getSourceManager().getExpansionLoc(loc));
}

bool IsLibraryOnlySpecialization(
    const clang::ClassTemplateSpecializationDecl *decl) {
  auto &ctx = decl->getASTContext();
  // LibraryUses finds which of ours are used.
  return !IsInLibraryHeader(decl) &&
         IsInstantiatedInSystemHeader(ctx, decl->getPointOfInstantiation()) &&
         HasLibraryInternalArgument(ctx, decl->getTemplateArgs().asArray());
}

bool IsLibraryOnlySpecialization(const clang::FunctionDecl *decl) {
  auto &ctx = decl->getASTContext();
  auto args = decl->getTemplateSpecializationArgs();
  return args && !IsInLibraryHeader(decl) &&
         IsInstantiatedInSystemHeader(ctx, decl->getPointOfInstantiation()) &&
         HasLibraryInternalArgument(ctx, args->asArray());
}

bool ForEachHiddenSpecialization(clang::Decl *decl,
                                 llvm::function_ref<bool(clang::Decl *)> fn) {
  // A partial specialization of ours, of a class template of the library.
  if (auto *partial =
          llvm::dyn_cast_or_null<clang::ClassTemplatePartialSpecializationDecl>(
              decl)) {
    auto *tmpl = partial->getSpecializedTemplate()->getCanonicalDecl();
    if (!decl->getASTContext().getSourceManager().isInSystemHeader(
            tmpl->getLocation())) {
      return true;
    }
    for (auto *spec : tmpl->specializations()) {
      if (!spec->isExplicitSpecialization() &&
          spec->getSpecializedTemplateOrPartial()
                  .dyn_cast<
                      clang::ClassTemplatePartialSpecializationDecl *>() ==
              partial &&
          !fn(spec)) {
        return false;
      }
    }
    return true;
  }
  auto *tmpl = llvm::dyn_cast_or_null<clang::RedeclarableTemplateDecl>(decl);
  if (!tmpl || tmpl->isCanonicalDecl() ||
      !decl->getASTContext().getSourceManager().isInSystemHeader(
          tmpl->getCanonicalDecl()->getLocation())) {
    return true;
  }
  auto visit = [&](auto *tmpl) {
    if (!tmpl->isThisDeclarationADefinition()) {
      return true;
    }
    for (auto *spec : tmpl->specializations()) {
      if (spec->getTemplateSpecializationKind() !=
              clang::TSK_ExplicitSpecialization &&
          !fn(spec)) {
        return false;
      }
    }
    return true;
  };
  if (auto *function = llvm::dyn_cast<clang::FunctionTemplateDecl>(tmpl)) {
    return visit(function);
  }
  if (auto *record = llvm::dyn_cast<clang::ClassTemplateDecl>(tmpl)) {
    return visit(record);
  }
  return true;
}

bool IsAbstractUserClass(const clang::RecordDecl *decl) {
  auto cxx = llvm::dyn_cast<clang::CXXRecordDecl>(decl);
  auto definition = cxx ? cxx->getDefinition() : nullptr;
  return definition && IsUserDefinedDecl(definition) &&
         definition->isAbstract() && !UsesVTable(definition);
}

namespace {
// The classes with virtual methods of the program, by name, as each
// translation unit has its own declarations of them.
struct Hierarchies {
  struct Class {
    // The classes related to it by inheritance.
    std::set<std::string> relatives;
    // Whether traits can't represent it, or how it is used.
    bool needs_vtable = false;
    bool is_base = false;
  };
  std::map<std::string, Class> classes;
  std::set<std::string> with_vtable;
  llvm::DenseMap<const clang::CXXRecordDecl *, bool> cache;
};
Hierarchies hierarchies;

std::string GetHierarchyKey(const clang::CXXRecordDecl *decl) {
  clang::QualType type = decl->getASTContext().getCanonicalTagType(decl);
  return type.getAsString();
}

bool HasEmptyBody(const clang::FunctionDecl *fn) {
  auto *body = clang::dyn_cast_or_null<clang::CompoundStmt>(fn->getBody());
  return !fn->isUserProvided() || (body && body->body_empty());
}

// Whether decl only has virtual methods, such that it can be a trait. The names
// of overloaded ones depend on the class, so they need virtual tables.
bool IsInterface(const clang::CXXRecordDecl *decl) {
  return decl->isAbstract() && decl->field_empty() &&
         decl->getNumBases() == 0 &&
         llvm::all_of(decl->methods(), [](const clang::CXXMethodDecl *method) {
           if (clang::isa<clang::CXXConstructorDecl, clang::CXXDestructorDecl>(
                   method)) {
             return HasEmptyBody(method) && !method->isPureVirtual();
           }
           return method->isImplicit() ||
                  (method->isVirtual() && !IsOverloadedMethod(method));
         });
}

// Whether decl only has the virtual methods of an interface, which it
// implements the trait of.
bool IsImplementor(const clang::CXXRecordDecl *decl) {
  if (decl->isAbstract() || decl->getNumBases() != 1) {
    return false;
  }
  auto *base = decl->bases_begin()->getType()->getAsCXXRecordDecl();
  return base && !decl->bases_begin()->isVirtual() && IsUserDefinedDecl(base) &&
         IsInterface(base->getDefinition()) &&
         llvm::all_of(decl->methods(), [](const clang::CXXMethodDecl *method) {
           return !method->isVirtual() ||
                  clang::isa<clang::CXXDestructorDecl>(method) ||
                  (method->size_overridden_methods() != 0 &&
                   !IsOverloadedMethod(method));
         });
}

// Whether the only virtual method of decl is its destructor, which then isn't
// called through a pointer to a base.
bool OnlyHasVirtualDestructor(const clang::CXXRecordDecl *decl) {
  return !decl->isAbstract() && decl->getNumBases() == 0 &&
         llvm::all_of(decl->methods(), [](const clang::CXXMethodDecl *method) {
           return !method->isVirtual() ||
                  clang::isa<clang::CXXDestructorDecl>(method);
         });
}

class HierarchyVisitor : public ProgramVisitor<HierarchyVisitor> {
public:
  explicit HierarchyVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitImplicitCode() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (decl &&
        !clang::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(decl) &&
        ctx_.getSourceManager().isInSystemHeader(decl->getLocation())) {
      return true;
    }
    if (!ForEachHiddenSpecialization(
            decl, [&](clang::Decl *spec) { return TraverseDecl(spec); })) {
      return false;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitCXXRecordDecl(const clang::CXXRecordDecl *decl) {
    if (!decl->isThisDeclarationADefinition() || decl->isDependentContext() ||
        decl->isInvalidDecl() || !decl->isPolymorphic()) {
      return true;
    }
    auto key = GetHierarchyKey(decl);
    auto &entry = hierarchies.classes[key];
    entry.needs_vtable |= (!IsInterface(decl) && !IsImplementor(decl) &&
                           !OnlyHasVirtualDestructor(decl)) ||
                          HasMemberAllocation(decl, /*is_array=*/false);
    for (const auto &specifier : decl->bases()) {
      auto *base = specifier.getType()->getAsCXXRecordDecl();
      if (!base || !base->isPolymorphic() || !IsUserDefinedDecl(base)) {
        continue;
      }
      auto base_key = GetHierarchyKey(base);
      auto &base_entry = hierarchies.classes[base_key];
      base_entry.relatives.insert(key);
      base_entry.is_base = true;
      hierarchies.classes[key].relatives.insert(base_key);
      base_entry.needs_vtable |= !IsInterface(base->getDefinition());
    }
    return true;
  }

  bool VisitExpr(const clang::Expr *expr) {
    AddType(expr->getType());
    return true;
  }

  bool VisitValueDecl(const clang::ValueDecl *decl) {
    AddType(decl->getType());
    return true;
  }

  bool VisitCXXDynamicCastExpr(const clang::CXXDynamicCastExpr *expr) {
    RequireVTable(expr->getSubExpr()->getType());
    return true;
  }

  bool VisitCXXTypeidExpr(const clang::CXXTypeidExpr *expr) {
    if (!expr->isTypeOperand() && expr->isPotentiallyEvaluated()) {
      hierarchies
          .classes[GetHierarchyKey(
              expr->getExprOperand()->getType()->getAsCXXRecordDecl())]
          .needs_vtable = true;
    }
    return true;
  }

  // An object in raw memory has no Value that a trait object can share.
  bool VisitCXXNewExpr(const clang::CXXNewExpr *expr) {
    auto *decl = expr->getAllocatedType()->getAsCXXRecordDecl();
    if (expr->getNumPlacementArgs() != 0 && decl && decl->hasDefinition() &&
        !decl->isDependentContext() && decl->isPolymorphic() &&
        IsUserDefinedDecl(decl)) {
      hierarchies.classes[GetHierarchyKey(decl)].needs_vtable = true;
    }
    return true;
  }

  bool VisitCXXDeleteExpr(const clang::CXXDeleteExpr *expr) {
    RequireVTable(expr->getDestroyedType());
    return true;
  }

  bool VisitCastExpr(const clang::CastExpr *expr) {
    if (expr->getCastKind() == clang::CK_BaseToDerived) {
      RequireVTable(expr->getSubExpr()->getType());
    } else if (expr->getCastKind() == clang::CK_NullToPointer) {
      RequireVTable(expr->getType());
    }
    return true;
  }

  // A pointer to a trait object can't be null, or a part of a record.
  bool VisitFieldDecl(const clang::FieldDecl *decl) {
    RequireVTable(StripPointersAndArrays(decl->getType().getCanonicalType()));
    return true;
  }

  bool VisitVarDecl(const clang::VarDecl *decl) {
    auto *function =
        clang::dyn_cast<clang::FunctionDecl>(decl->getDeclContext());
    if (!function || !function->isImplicit()) {
      RequireVTableForReference(decl->getType());
    }
    if (!decl->hasInit() && !clang::isa<clang::ParmVarDecl>(decl)) {
      RequireVTable(StripPointersAndArrays(decl->getType().getCanonicalType()));
    }
    return true;
  }

  // A method of a trait has no address.
  bool VisitUnaryOperator(const clang::UnaryOperator *expr) {
    if (expr->getOpcode() != clang::UO_AddrOf) {
      return true;
    }
    if (auto *type = expr->getType()->getAs<clang::MemberPointerType>();
        type && type->isMemberFunctionPointer() &&
        !type->isInstantiationDependentType()) {
      RequireVTable(
          ctx_.getCanonicalTagType(type->getMostRecentCXXRecordDecl()));
    }
    return true;
  }

  // Generic code may do anything with a class.
  bool VisitFunctionDecl(const clang::FunctionDecl *decl) {
    // The method of a trait can't be both abstract and defined.
    if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(decl);
        method && method->isPureVirtual() && method->isDefined() &&
        !clang::isa<clang::CXXDestructorDecl>(method) &&
        !method->isDependentContext()) {
      RequireVTable(ctx_.getCanonicalTagType(method->getParent()));
    }
    if (!decl->isImplicit()) {
      RequireVTableForReference(decl->getReturnType());
    }
    AddTemplateArgs(decl->getTemplateSpecializationArgs());
    return true;
  }

  bool VisitDeclRefExpr(const clang::DeclRefExpr *expr) {
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(expr->getDecl());
        function && !expr->isInstantiationDependent()) {
      AddTemplateArgs(function->getTemplateSpecializationArgs());
    }
    return true;
  }

private:
  void AddTemplateArgs(const clang::TemplateArgumentList *args) {
    if (!args) {
      return;
    }
    for (const auto &arg : args->asArray()) {
      if (arg.getKind() == clang::TemplateArgument::Type) {
        RequireVTable(
            StripPointersAndArrays(arg.getAsType().getCanonicalType()),
            /*through_pointer=*/false);
      }
    }
  }

  // The class templates that take an abstract class, such as
  // std::unique_ptr<T>, delete its objects.
  void AddType(clang::QualType type) {
    if (type.isNull() || type->isDependentType()) {
      return;
    }
    type = StripPointersAndArrays(type.getCanonicalType());
    if (!seen_.insert(type.getTypePtr()).second) {
      return;
    }
    if (auto *fn = type->getAs<clang::FunctionProtoType>()) {
      AddType(fn->getReturnType());
      for (auto param : fn->param_types()) {
        AddType(param);
      }
      return;
    }
    auto *spec = llvm::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
        type->getAsCXXRecordDecl());
    if (!spec || spec->isDependentContext()) {
      return;
    }
    for (const auto &arg : spec->getTemplateArgs().asArray()) {
      if (arg.getKind() == clang::TemplateArgument::Type) {
        RequireVTable(arg.getAsType(), /*through_pointer=*/false);
        AddType(arg.getAsType());
      }
    }
  }

  // Only a pointer can be one to a trait object.
  void RequireVTableForReference(clang::QualType type) {
    if (type->isReferenceType()) {
      RequireVTable(type->getPointeeType());
    }
  }

  // A trait object can't be converted back to its class, or deleted.
  void RequireVTable(clang::QualType type, bool through_pointer = true) {
    if (type.isNull() || type->isDependentType()) {
      return;
    }
    if (through_pointer && type->isPointerType()) {
      type = type->getPointeeType();
    }
    auto *decl = type->getAsCXXRecordDecl();
    if (decl && decl->hasDefinition() && decl->isAbstract()) {
      hierarchies.classes[GetHierarchyKey(decl)].needs_vtable = true;
    }
  }

  clang::ASTContext &ctx_;
  llvm::DenseSet<const clang::Type *> seen_;
};
} // namespace

void CollectHierarchies(clang::ASTContext &ctx) {
  hierarchies.cache.clear();
  HierarchyVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
  // A whole hierarchy is translated in the same way.
  hierarchies.with_vtable.clear();
  std::vector<std::string> pending;
  for (const auto &[name, entry] : hierarchies.classes) {
    // A trait object is always allocated by Rust.
    if (entry.needs_vtable || ReplacesAllocationFunctions()) {
      pending.push_back(name);
    }
  }
  while (!pending.empty()) {
    auto name = std::move(pending.back());
    pending.pop_back();
    if (hierarchies.with_vtable.insert(name).second) {
      const auto &relatives = hierarchies.classes[name].relatives;
      pending.insert(pending.end(), relatives.begin(), relatives.end());
    }
  }
}

bool UsesVTable(const clang::CXXRecordDecl *decl) {
  if (hierarchies.with_vtable.empty() || !decl->hasDefinition() ||
      decl->isDependentContext() || !decl->isPolymorphic()) {
    return false;
  }
  auto [it, inserted] =
      hierarchies.cache.try_emplace(decl->getCanonicalDecl(), false);
  if (inserted) {
    it->second = hierarchies.with_vtable.contains(GetHierarchyKey(decl));
  }
  return it->second;
}

bool IsPolymorphicBase(const clang::CXXRecordDecl *decl) {
  auto entry = hierarchies.classes.find(GetHierarchyKey(decl));
  return entry != hierarchies.classes.end() && entry->second.is_base;
}

// Whether the class that method returns a pointer to can't be found from the
// virtual base that the overridden method returns a pointer to.
static bool ReturnsVirtuallyDerived(const clang::CXXMethodDecl *method,
                                    const clang::CXXMethodDecl *overridden) {
  auto *derived = method->getReturnType()->getPointeeCXXRecordDecl();
  auto *base = overridden->getReturnType()->getPointeeCXXRecordDecl();
  return derived && base && derived->hasDefinition() &&
         derived->isVirtuallyDerivedFrom(base);
}

const clang::CXXMethodDecl *
GetIntroducingMethod(const clang::CXXMethodDecl *method) {
  while (true) {
    auto overridden =
        llvm::find_if(method->overridden_methods(), [](const auto *base) {
          return UsesVTable(base->getParent());
        });
    if (overridden == method->overridden_methods().end() ||
        ReturnsVirtuallyDerived(method, *overridden)) {
      return method->getCanonicalDecl();
    }
    method = *overridden;
  }
}

bool HasVPtr(const clang::CXXRecordDecl *decl) {
  decl = decl->getDefinition();
  return decl && UsesVTable(decl) &&
         llvm::any_of(decl->methods(), [](const clang::CXXMethodDecl *method) {
           return method->isVirtual() &&
                  GetIntroducingMethod(method) == method->getCanonicalDecl();
         });
}

bool IntroducesVirtualDestructor(const clang::CXXRecordDecl *decl) {
  auto *dtor = decl->getDefinition()->getDestructor();
  return dtor && dtor->isVirtual() &&
         GetIntroducingMethod(dtor) == dtor->getCanonicalDecl();
}

bool HasVirtualDelete(const clang::CXXRecordDecl *decl) {
  auto *definition = decl->getDefinition();
  auto *dtor = definition ? definition->getDestructor() : nullptr;
  return dtor && dtor->isVirtual() && UsesVTable(definition);
}

std::vector<BasePath> GetVPtrPaths(const clang::CXXRecordDecl *decl,
                                   bool complete) {
  std::vector<BasePath> paths;
  for (auto *field : GetAllFields(decl->getDefinition())) {
    auto *base = GetBaseOfField(field);
    if (!base) {
      break;
    }
    if (base->isVirtual() && !complete) {
      continue;
    }
    for (auto &rest : GetVPtrPaths(field->getType()->getAsCXXRecordDecl(),
                                   /*complete=*/false)) {
      rest.insert(rest.begin(), field);
      paths.push_back(std::move(rest));
    }
  }
  if (HasVPtr(decl)) {
    paths.emplace_back();
  }
  return paths;
}

BasePath GetPathToBase(const clang::CXXRecordDecl *decl,
                       const clang::CXXRecordDecl *base) {
  if (decl->getCanonicalDecl() == base->getCanonicalDecl()) {
    return {};
  }
  for (auto *field : GetVirtualBaseFields(decl)) {
    if (field->getType()->getAsCXXRecordDecl()->getCanonicalDecl() ==
        base->getCanonicalDecl()) {
      return {field};
    }
  }
  for (auto *field : GetAllFields(decl->getDefinition())) {
    if (!GetBaseOfField(field)) {
      break;
    }
    auto *record = field->getType()->getAsCXXRecordDecl();
    if (record->getCanonicalDecl() == base->getCanonicalDecl() ||
        record->isDerivedFrom(base)) {
      auto path = GetPathToBase(record, base);
      path.insert(path.begin(), field);
      return path;
    }
  }
  return {};
}

const clang::CXXMethodDecl *GetOverrider(const clang::CXXRecordDecl *decl,
                                         const clang::CXXMethodDecl *method) {
  std::function<bool(const clang::CXXMethodDecl *)> overrides =
      [&](const clang::CXXMethodDecl *candidate) {
        return candidate->getCanonicalDecl() == method->getCanonicalDecl() ||
               llvm::any_of(candidate->overridden_methods(), overrides);
      };
  auto it = llvm::find_if(decl->getDefinition()->methods(), [&](auto *own) {
    return own->isVirtual() && overrides(own);
  });
  return it == decl->getDefinition()->methods().end() ? nullptr : *it;
}

const clang::CXXMethodDecl *
GetFinalOverrider(const clang::CXXRecordDecl *decl,
                  const clang::CXXMethodDecl *method) {
  clang::CXXFinalOverriderMap overriders;
  decl->getDefinition()->getFinalOverriders(overriders);
  for (const auto &[overridden, subobjects] : overriders) {
    if (overridden->getCanonicalDecl() != method->getCanonicalDecl()) {
      continue;
    }
    // Those of an ambiguous one can't be called.
    for (const auto &[subobject, methods] : subobjects) {
      return methods.back().Method;
    }
  }
  return method;
}

bool IsTraitMethod(const clang::CXXMethodDecl *method) {
  return method->isVirtual() && !UsesVTable(method->getParent());
}

namespace {
// The fields that hold the base classes of the records of a translation unit,
// which are not in the AST of the records.
struct BaseFields {
  llvm::DenseMap<const clang::CXXRecordDecl *, std::vector<clang::FieldDecl *>>
      by_record;
  struct Base {
    const clang::CXXRecordDecl *derived;
    const clang::CXXBaseSpecifier *specifier;
  };
  llvm::DenseMap<const clang::FieldDecl *, Base> bases;
  // The pointers to the virtual bases, by the fields that hold the bases.
  llvm::DenseMap<const clang::FieldDecl *, clang::FieldDecl *> pointers;
};
BaseFields base_fields;
} // namespace

void ResetBaseFields() {
  base_fields.by_record.clear();
  base_fields.bases.clear();
  base_fields.pointers.clear();
}

bool IsBaseWithoutState(const clang::CXXRecordDecl *base) {
  // The base of a class is complete, unless the class is a template.
  if (!base || !base->hasDefinition()) {
    return true;
  }
  // A lambda without captures is a function value in Rust.
  if (base->isLambda()) {
    return false;
  }
  if (IsUserDefinedDecl(base)) {
    return IsAbstractUserClass(base);
  }
  // E.g., std::true_type, or std::iterator.
  return base->isEmpty() && base->hasTrivialDefaultConstructor() &&
         base->hasTrivialDestructor();
}

static const std::vector<clang::FieldDecl *> &
GetBaseFields(const clang::CXXRecordDecl *decl) {
  auto [it, inserted] = base_fields.by_record.try_emplace(decl);
  if (!inserted || !decl->hasDefinition() || decl->isDependentContext() ||
      decl->isLambda() || !IsUserDefinedDecl(decl)) {
    return it->second;
  }
  auto &ctx = decl->getASTContext();
  std::vector<clang::FieldDecl *> fields;
  // The fields are in a class of their own, as clang doesn't expect decl to
  // have them. It is invalid so that clang doesn't evaluate accesses to them.
  auto *parent = clang::CXXRecordDecl::Create(
      ctx, decl->getTagKind(),
      const_cast<clang::DeclContext *>(decl->getDeclContext()),
      decl->getBeginLoc(), decl->getLocation(), decl->getIdentifier());
  parent->setImplicit();
  parent->setInvalidDecl();
  auto create = [&](const clang::CXXBaseSpecifier &base,
                    const std::string &name, unsigned index,
                    clang::QualType type) {
    auto *field = clang::FieldDecl::Create(
        ctx, parent, base.getBeginLoc(), base.getBeginLoc(),
        &ctx.Idents.get(index == 0 ? name : std::format("{}_{}", name, index)),
        type, ctx.getTrivialTypeSourceInfo(type, base.getBeginLoc()),
        /*BW=*/nullptr, /*Mutable=*/false, clang::ICIS_NoInit);
    field->setImplicit();
    field->setAccess(clang::AS_public);
    return field;
  };
  auto add = [&](const auto &bases, bool is_virtual) {
    unsigned index = 0;
    for (const auto &base : bases) {
      if (base.isVirtual() != is_virtual ||
          IsBaseWithoutState(base.getType()->getAsCXXRecordDecl())) {
        continue;
      }
      auto type = base.getType().getUnqualifiedType();
      auto *field =
          create(base, is_virtual ? "__vbase" : "__base", index, type);
      base_fields.bases[field] = {decl, &base};
      if (is_virtual) {
        base_fields.pointers[field] =
            create(base, "__vbase_ptr", index, ctx.getPointerType(type));
      }
      fields.push_back(field);
      ++index;
    }
  };
  // The virtual bases of all the bases are constructed first.
  add(decl->vbases(), /*is_virtual=*/true);
  add(decl->bases(), /*is_virtual=*/false);
  return base_fields.by_record[decl] = std::move(fields);
}

const clang::CXXBaseSpecifier *GetBaseOfField(const clang::FieldDecl *field) {
  auto it = base_fields.bases.find(field);
  return it == base_fields.bases.end() ? nullptr : it->second.specifier;
}

std::vector<clang::FieldDecl *>
GetVirtualBaseFields(const clang::CXXRecordDecl *decl) {
  std::vector<clang::FieldDecl *> fields;
  if (decl->hasDefinition() && decl->getNumVBases() != 0) {
    for (auto *field : GetBaseFields(decl->getDefinition())) {
      if (GetBaseOfField(field)->isVirtual()) {
        fields.push_back(field);
      }
    }
  }
  return fields;
}

clang::FieldDecl *GetVirtualBasePointer(const clang::FieldDecl *field) {
  auto it = base_fields.pointers.find(field);
  return it == base_fields.pointers.end() ? nullptr : it->second;
}

bool IsDirectBase(const clang::FieldDecl *field) {
  return llvm::any_of(GetRecordOfField(field)->bases(), [&](const auto &base) {
    return base.isVirtual() && field->getASTContext().hasSameUnqualifiedType(
                                   base.getType(), field->getType());
  });
}

const clang::CXXRecordDecl *GetRecordOfField(const clang::FieldDecl *field) {
  auto it = base_fields.bases.find(field);
  return it == base_fields.bases.end()
             ? clang::dyn_cast<clang::CXXRecordDecl>(field->getParent())
             : it->second.derived;
}

clang::FieldDecl *GetBaseField(const clang::CXXRecordDecl *decl,
                               const clang::CXXBaseSpecifier *base) {
  auto type = base->getType()->getCanonicalTypeUnqualified();
  for (auto *field : GetBaseFields(decl->getDefinition())) {
    if (field->getType()->getCanonicalTypeUnqualified() == type &&
        GetBaseOfField(field)->isVirtual() == base->isVirtual()) {
      return field;
    }
  }
  return nullptr;
}

std::vector<clang::FieldDecl *> GetAllFields(const clang::RecordDecl *decl) {
  std::vector<clang::FieldDecl *> fields;
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
    fields = GetBaseFields(cxx);
  }
  // Unnamed bit-fields are only padding.
  llvm::copy_if(decl->fields(), std::back_inserter(fields),
                [](auto *field) { return !field->isUnnamedBitField(); });
  return fields;
}

bool HasStorageOfVirtualBases(const clang::CXXRecordDecl *record) {
  if (!IsUserDefinedDecl(record)) {
    return false;
  }
  auto has_storage = [](clang::QualType type) {
    auto *part = type.getNonReferenceType()
                     ->getBaseElementTypeUnsafe()
                     ->getAsCXXRecordDecl();
    return !type->isReferenceType() && part && part->hasDefinition() &&
           HasStorageOfVirtualBases(part->getDefinition());
  };
  return record->getNumVBases() != 0 ||
         llvm::any_of(
             record->bases(),
             [&](const auto &base) { return has_storage(base.getType()); }) ||
         llvm::any_of(record->fields(), [&](const auto *field) {
           return has_storage(field->getType());
         });
}

static bool HasStorageOfVirtualBases(clang::QualType type) {
  auto *record = type->getBaseElementTypeUnsafe()->getAsCXXRecordDecl();
  return record && record->hasDefinition() &&
         HasStorageOfVirtualBases(record->getDefinition());
}

std::optional<uint64_t> GetPackedAlignment(const clang::RecordDecl *decl) {
  auto &ctx = decl->getASTContext();
  auto *pack = decl->getAttr<clang::MaxFieldAlignmentAttr>();
  if (!decl->hasAttr<clang::PackedAttr>() && !pack) {
    return std::nullopt;
  }
  uint64_t alignment = decl->hasAttr<clang::PackedAttr>()
                           ? 1
                           : pack->getAlignment() / ctx.getCharWidth();
  bool packs = llvm::any_of(decl->fields(), [&](const auto *field) {
    return ctx.getTypeAlignInChars(field->getType()).getQuantity() >
           static_cast<int64_t>(alignment);
  });
  return packs ? std::optional(alignment) : std::nullopt;
}

bool OmitsVPtr(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || !cxx->isDynamicClass()) {
    return false;
  }
  return !HasVPtr(cxx) &&
         llvm::none_of(GetBaseFields(cxx), [](const auto *base) {
           auto *record = base->getType()->getAsCXXRecordDecl();
           return record->isDynamicClass() && !OmitsVPtr(record);
         });
}

uint64_t GetRustAlignment(const clang::ASTContext &ctx, clang::QualType type) {
  // The name of a type may have an alignment of its own, which Rust's has not.
  type = type.getCanonicalType();
  if (auto *record = ctx.getBaseElementType(type)->getAsRecordDecl()) {
    if (auto packed = GetPackedAlignment(record->getDefinitionOrSelf())) {
      return *packed * ctx.getCharWidth();
    }
  }
  return ctx.getTypeAlign(type);
}

uint64_t GetFieldAlignment(const clang::RecordDecl *decl) {
  auto &ctx = decl->getASTContext();
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  uint64_t alignment =
      cxx && HasVPtr(cxx) ? ctx.getTypeAlign(ctx.VoidPtrTy) : uint64_t{8};
  for (auto *field : GetAllFields(decl)) {
    if (!field->isBitField()) {
      alignment = std::max<uint64_t>(
          alignment, field->getType()->isReferenceType()
                         ? ctx.getTypeAlign(ctx.VoidPtrTy)
                         : GetRustAlignment(ctx, field->getType()));
    }
  }
  return alignment / 8;
}

std::optional<uint64_t> GetExtraAlignment(const clang::VarDecl *decl) {
  auto &ctx = decl->getASTContext();
  auto type = decl->getType();
  if (clang::isa<clang::ParmVarDecl>(decl) || type->isReferenceType() ||
      type->isDependentType() || type->isIncompleteType() ||
      type->isVariableArrayType()) {
    return std::nullopt;
  }
  auto alignment = static_cast<uint64_t>(
      ctx.getDeclAlign(decl, /*ForAlignof=*/true).getQuantity());
  if (alignment * 8 <= GetRustAlignment(ctx, type.getCanonicalType())) {
    return std::nullopt;
  }
  // The largest one of libcc2rs::Alignment.
  return std::min<uint64_t>(alignment, 4096);
}

bool IsUnalignedPlace(const clang::ASTContext &ctx, const clang::Expr *expr) {
  auto alignment = ctx.getTypeAlignInChars(expr->getType()).getQuantity();
  for (;;) {
    expr = expr->IgnoreParenNoopCasts(ctx);
    if (auto *subscript = clang::dyn_cast<clang::ArraySubscriptExpr>(expr)) {
      expr = subscript->getBase()->IgnoreParenImpCasts();
      if (!expr->getType()->isArrayType()) {
        return false;
      }
      continue;
    }
    auto *member = clang::dyn_cast<clang::MemberExpr>(expr);
    auto *field =
        member ? clang::dyn_cast<clang::FieldDecl>(member->getMemberDecl())
               : nullptr;
    if (!field || field->getType()->isReferenceType()) {
      return false;
    }
    if (auto packed = GetPackedAlignment(field->getParent());
        packed && static_cast<int64_t>(*packed) < alignment) {
      return true;
    }
    if (member->isArrow()) {
      return false;
    }
    expr = member->getBase();
  }
}

std::vector<BitStorage> GetBitStorages(const clang::RecordDecl *decl) {
  std::vector<BitStorage> storages;
  if (decl->isUnion()) {
    // Each has its own bytes, at the address of the union.
    for (auto *field : decl->fields()) {
      if (field->isBitField() && !field->isUnnamedBitField()) {
        storages.push_back({GetNamedDeclAsString(field), 0,
                            llvm::divideCeil(field->getBitWidthValue(), 8),
                            field});
      }
    }
    return storages;
  }
  auto &ctx = decl->getASTContext();
  const auto &layout = ctx.getASTRecordLayout(decl);
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  // The end of the previous field, in bits.
  uint64_t end =
      cxx && HasVPtr(cxx) ? ctx.getTypeSize(ctx.VoidPtrTy) : uint64_t{0};
  if (cxx) {
    for (auto *base : GetBaseFields(cxx)) {
      end = std::max(end, GetFieldByteOffset(base) * 8 +
                              ctx.getTypeSize(base->getType()));
    }
  }
  bool pads = !OmitsVPtr(decl) &&
              !HasStorageOfVirtualBases(ctx.getCanonicalTagType(decl));
  BitStorage *open = nullptr;
  for (auto *field : decl->fields()) {
    uint64_t offset = layout.getFieldOffset(field->getFieldIndex());
    if (!field->isBitField()) {
      if (open) {
        // Up to the field, as its alignment may be smaller than the padding.
        open->size = offset / 8 - open->offset;
        if (!open->before) {
          open->before = field;
        }
        open = nullptr;
      } else if (auto packed = GetPackedAlignment(decl); pads) {
        // The alignment of the field may be larger than that of its type.
        uint64_t alignment = GetRustAlignment(ctx, field->getType());
        if (packed) {
          alignment = std::min(alignment, *packed * 8);
        }
        if (auto natural = llvm::alignTo(end, alignment); natural < offset) {
          storages.push_back(BitStorage{std::format("__pad{}", storages.size()),
                                        end / 8, (offset - end) / 8, field});
        }
      }
      end = offset + ctx.getTypeSize(field->getType());
      continue;
    }
    if (!open) {
      open = &storages.emplace_back(
          BitStorage{std::format("__bits{}", storages.size()),
                     std::min(end, offset) / 8, 0, nullptr});
    }
    if (!open->before && !field->isUnnamedBitField()) {
      open->before = field;
    }
    open->size =
        llvm::divideCeil(offset + field->getBitWidthValue(), 8) - open->offset;
  }
  if (auto size = static_cast<uint64_t>(layout.getSize().getQuantity());
      GetPackedAlignment(decl)) {
    // Rust doesn't pad a packed struct to a larger alignment.
    if (open) {
      open->size = size - open->offset;
    } else if (size * 8 > end) {
      storages.push_back(BitStorage{std::format("__pad{}", storages.size()),
                                    end / 8, size - end / 8, nullptr});
    }
  }
  return storages;
}

// The offset of a field of a record with storage of virtual bases.
static uint64_t GetStorageOffset(const clang::CXXRecordDecl *record,
                                 const clang::FieldDecl *until) {
  auto &ctx = record->getASTContext();
  uint64_t pointer = ctx.getTypeSizeInChars(ctx.VoidPtrTy).getQuantity();
  uint64_t offset = HasVPtr(record) ? pointer : 0;
  for (auto *field : GetAllFields(record)) {
    if (GetVirtualBasePointer(field)) {
      offset = llvm::alignTo(offset, pointer) + pointer;
    }
    offset = llvm::alignTo(
        offset, ctx.getTypeAlignInChars(field->getType()).getQuantity());
    if (field == until) {
      break;
    }
    offset += GetByteSize(ctx, field->getType());
  }
  return offset;
}

uint64_t GetByteSize(clang::ASTContext &ctx, clang::QualType type) {
  return ctx.getTypeSizeInChars(type).getQuantity();
}

uint64_t GetFieldByteOffset(const clang::FieldDecl *field) {
  auto &ctx = field->getASTContext();
  if (auto *record = GetRecordOfField(field);
      record && HasStorageOfVirtualBases(ctx.getCanonicalTagType(record))) {
    return GetStorageOffset(record->getDefinition(), field);
  }
  if (auto *base = GetBaseOfField(field)) {
    const auto &layout = ctx.getASTRecordLayout(GetRecordOfField(field));
    auto *record = base->getType()->getAsCXXRecordDecl();
    return (base->isVirtual() ? layout.getVBaseClassOffset(record)
                              : layout.getBaseClassOffset(record))
        .getQuantity();
  }
  return ctx.getASTRecordLayout(field->getParent())
             .getFieldOffset(field->getFieldIndex()) /
         8;
}

BasePath GetBasePath(const clang::CastExpr *expr) {
  bool to_derived = expr->getCastKind() == clang::CK_BaseToDerived;
  auto type = to_derived ? expr->getType() : expr->getSubExpr()->getType();
  if (type->isPointerType()) {
    type = type->getPointeeType();
  }
  auto *record = type->getAsCXXRecordDecl();
  std::vector<clang::FieldDecl *> fields;
  for (const auto *base : expr->path()) {
    // A library class is not converted between its own bases.
    if (!fields.empty() && !IsUserDefinedDecl(record)) {
      break;
    }
    auto *field = record ? GetBaseField(record, base) : nullptr;
    if (!field) {
      return {};
    }
    fields.push_back(field);
    record = base->getType()->getAsCXXRecordDecl();
  }
  return fields;
}

clang::Expr *GetBoundTemporary(clang::Expr *expr) {
  expr = expr->IgnoreParens();
  while (auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(expr)) {
    if ((cast->getCastKind() == clang::CK_DerivedToBase ||
         cast->getCastKind() == clang::CK_UncheckedDerivedToBase) &&
        !GetBasePath(cast).empty()) {
      return nullptr;
    }
    expr = cast->getSubExpr()->IgnoreParens();
  }
  return clang::isa<clang::MaterializeTemporaryExpr>(expr) ? expr : nullptr;
}

bool ExprHasUserDefinedDecl(const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  if (const auto *rewritten =
          llvm::dyn_cast<clang::CXXRewrittenBinaryOperator>(expr)) {
    expr = rewritten->getDecomposedForm().InnerBinOp;
  }
  const clang::Decl *decl = nullptr;
  if (const auto *call = llvm::dyn_cast<clang::CallExpr>(expr)) {
    decl = call->getDirectCallee();
  } else if (const auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(expr)) {
    decl = ref->getDecl();
  } else if (const auto *member = llvm::dyn_cast<clang::MemberExpr>(expr)) {
    decl = member->getMemberDecl();
  } else if (const auto *ctor = llvm::dyn_cast<clang::CXXConstructExpr>(expr)) {
    decl = ctor->getConstructor();
  }
  return decl && IsUserDefinedDecl(decl);
}

std::optional<clang::APValue> GetLibraryConstant(clang::ASTContext &ctx,
                                                 const clang::Expr *expr) {
  auto is_constant = [](const clang::APValue &value) {
    return value.isInt() || value.isFloat();
  };
  expr = expr->IgnoreParens();
  if (auto *call = llvm::dyn_cast<clang::CallExpr>(expr)) {
    auto *callee = call->getDirectCallee();
    clang::Expr::EvalResult result;
    if (!callee || !callee->isConstexpr() || callee->getNumParams() != 0 ||
        !(callee->isStatic() || !callee->isCXXClassMember()) ||
        IsUserDefinedDecl(callee) || !callee->getReturnType()->isScalarType() ||
        Mapper::Contains(ctx, call) || !call->EvaluateAsRValue(result, ctx) ||
        result.HasSideEffects || !is_constant(result.Val)) {
      return std::nullopt;
    }
    return result.Val;
  }
  const clang::ValueDecl *decl = nullptr;
  if (auto *decl_ref = llvm::dyn_cast<clang::DeclRefExpr>(expr)) {
    decl = decl_ref->getDecl();
  } else if (auto *member = llvm::dyn_cast<clang::MemberExpr>(expr);
             member && !member->getBase()->HasSideEffects(ctx)) {
    decl = member->getMemberDecl();
  }
  auto *var = llvm::dyn_cast_or_null<clang::VarDecl>(decl);
  if (!var || !var->isFileVarDecl() || var->isExternC() ||
      !var->getType()->isArithmeticType() ||
      (IsUserDefinedDecl(var) && !IsInLibraryHeader(var)) ||
      Mapper::Contains(ctx, expr) || !var->isUsableInConstantExpressions(ctx)) {
    return std::nullopt;
  }
  // The initializer may be of the declaration in the class.
  const clang::VarDecl *initialized = nullptr;
  if (!var->getAnyInitializer(initialized)) {
    return std::nullopt;
  }
  auto *value = initialized->evaluateValue();
  if (!value || !is_constant(*value)) {
    return std::nullopt;
  }
  return *value;
}

const clang::NamedDecl *GetFoundMemberDecl(const clang::MemberExpr *expr) {
  auto *member = expr->getMemberDecl();
  if (auto *shadow = llvm::dyn_cast<clang::UsingShadowDecl>(
          expr->getFoundDecl().getDecl());
      shadow && !IsUserDefinedDecl(member)) {
    return shadow;
  }
  return member;
}

clang::MemberExpr *GetMemberExpr(clang::Expr *expr) {
  expr = expr->IgnoreParens();
  auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr);
  if (auto *binding =
          ref ? clang::dyn_cast<clang::BindingDecl>(ref->getDecl()) : nullptr) {
    return GetMemberExpr(binding->getBinding());
  }
  return clang::dyn_cast<clang::MemberExpr>(expr);
}

bool IsTruncatedBitField(const clang::ASTContext &ctx,
                         const clang::FieldDecl *field) {
  return field->isBitField() && field->getType()->isIntegerType() &&
         !field->getType()->isBooleanType() &&
         !field->getType()->isEnumeralType() &&
         field->getBitWidthValue() < ctx.getTypeSize(field->getType());
}

bool FitsBitField(const clang::ASTContext &ctx, const clang::FieldDecl *field,
                  const clang::Expr *value) {
  clang::Expr::EvalResult result;
  if (value->isValueDependent() || !value->EvaluateAsInt(result, ctx)) {
    return clang::isa<clang::ImplicitValueInitExpr>(value);
  }
  auto constant = result.Val.getInt();
  auto stored = constant.trunc(field->getBitWidthValue());
  stored.setIsSigned(field->getType()->isSignedIntegerType());
  return llvm::APSInt::isSameValue(stored, constant);
}

llvm::APSInt GetIntegerLiteralValue(const clang::ASTContext &ctx,
                                    const clang::IntegerLiteral *expr,
                                    const clang::QualType *type,
                                    bool char_is_signed) {
  auto value = expr->getValue();
  auto target = type ? *type : expr->getType();
  bool is_signed = false;
  if (target->isBuiltinType() && target->isIntegerType() &&
      !target->isBooleanType()) {
    value = value.zextOrTrunc(ctx.getIntWidth(target));
    is_signed =
        target->isSpecificBuiltinType(clang::BuiltinType::Char_S) ||
                target->isSpecificBuiltinType(clang::BuiltinType::Char_U)
            ? char_is_signed
            : target->isSignedIntegerType();
  }
  return llvm::APSInt(value, !is_signed);
}

bool IsUnsignedArithOp(const clang::BinaryOperator *expr) {
  clang::QualType lhs_type;
  clang::QualType rhs_type;
  bool add_or_mul_op = false;
  if (expr->isCompoundAssignmentOp()) {
    const auto *compound_assign_op =
        clang::cast<clang::CompoundAssignOperator>(expr);
    lhs_type = compound_assign_op->getComputationLHSType();
    rhs_type = compound_assign_op->getComputationResultType();
    add_or_mul_op = expr->getOpcode() <= clang::BO_SubAssign;
  } else {
    lhs_type = expr->getLHS()->getType();
    rhs_type = expr->getRHS()->getType();
    add_or_mul_op = expr->isAdditiveOp() || expr->isMultiplicativeOp();
  }
  return !expr->getType()->isPointerType() && add_or_mul_op &&
         (lhs_type->isUnsignedIntegerType() ||
          rhs_type->isUnsignedIntegerType());
}

bool IsMut(clang::QualType qual_type) {
  return !qual_type.isConstQualified() &&
         !(qual_type->isReferenceType() &&
           qual_type->getPointeeType().isConstQualified());
}

bool RustSizeDivergesFromC(clang::QualType qt) {
  qt = qt.getCanonicalType();
  // Records have Rc<RefCell<>> fields that diverge from the C size
  if (qt->isRecordType()) {
    return true;
  }
  if (auto *arr = qt->getAsArrayTypeUnsafe()) {
    return RustSizeDivergesFromC(arr->getElementType());
  }
  if (qt->isPointerType() || qt->isNullPtrType()) {
    return true;
  }
  return false;
}

std::vector<const clang::FieldDecl *>
GetFieldPath(const clang::ValueDecl *member) {
  std::vector<const clang::FieldDecl *> path;
  if (auto *indirect = clang::dyn_cast<clang::IndirectFieldDecl>(member)) {
    for (auto *link : indirect->chain()) {
      path.push_back(clang::cast<clang::FieldDecl>(link));
    }
  } else {
    path.push_back(clang::cast<clang::FieldDecl>(member));
  }
  return path;
}

bool IsMutatingCall(const clang::CallExpr *expr) {
  if (auto *callee = expr->getDirectCallee()) {
    if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee)) {
      return !method->isConst();
    }
  }
  return true;
}

// Calls fn on the defined instantiations of the method templates of decl.
static void ForEachTemplateInstantiation(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  for (auto d : decl->decls()) {
    if (auto function_template_decl =
            llvm::dyn_cast<clang::FunctionTemplateDecl>(d)) {
      for (auto s : function_template_decl->specializations()) {
        if (auto m = clang::dyn_cast<clang::CXXMethodDecl>(s);
            m && m->getDefinition() && !IsLibraryOnlySpecialization(m)) {
          fn(m);
        }
      }
    }
  }
}

void ForEachTemplateInstantiatedMethod(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  ForEachTemplateInstantiation(decl, [&](clang::CXXMethodDecl *method) {
    if (!clang::isa<clang::CXXConstructorDecl>(method)) {
      fn(method);
    }
  });
}

void ForEachMethod(const clang::CXXRecordDecl *decl,
                   llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  for (auto *method : decl->methods()) {
    fn(method);
  }
  ForEachTemplateInstantiatedMethod(decl, fn);
}

const char *GetIncDecMethod(clang::UnaryOperatorKind opcode) {
  switch (opcode) {
  case clang::UO_PostInc:
    return "postfix_inc";
  case clang::UO_PostDec:
    return "postfix_dec";
  case clang::UO_PreInc:
    return "prefix_inc";
  case clang::UO_PreDec:
    return "prefix_dec";
  default:
    return nullptr;
  }
}

bool IsOverloadedMethod(const clang::CXXMethodDecl *decl) {
  if (decl->getTemplateSpecializationArgs() != nullptr &&
      IsUserDefinedDecl(decl)) {
    return true;
  }
  const auto method_name = decl->getNameAsString();
  const auto *record = decl->getParent();
  return std::count_if(record->method_begin(), record->method_end(),
                       [&method_name](const auto *method) {
                         return method->getNameAsString() == method_name;
                       }) > 1;
}

unsigned GetMethodIndex(const clang::CXXMethodDecl *decl) {
  const clang::Decl *key = decl->getCanonicalDecl();
  if (auto *tmpl = decl->getPrimaryTemplate()) {
    key = tmpl->getCanonicalDecl();
  }
  unsigned index = 0;
  for (auto *d : decl->getParent()->decls()) {
    if (clang::isa<clang::CXXMethodDecl, clang::FunctionTemplateDecl>(d)) {
      ++index;
      if (d->getCanonicalDecl() == key) {
        return index;
      }
    }
  }
  assert(false && "method not found in its record");
  return 0;
}

const char *GetCopyOrMoveName(const clang::CXXMethodDecl *method) {
  // Its constraints aren't satisfied, or those of another are stricter.
  if (method->isIneligibleOrNotSelected()) {
    return nullptr;
  }
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
    if (ctor->isCopyConstructor()) {
      return "copy_from";
    }
    if (ctor->isMoveConstructor()) {
      return "move_from";
    }
    if (ctor->isDefaultConstructor() && ctor->getNumParams() == 0) {
      return "default_constructor";
    }
    return nullptr;
  }
  if (method->isCopyAssignmentOperator()) {
    return "copy_assign";
  }
  if (method->isMoveAssignmentOperator()) {
    return "move_assign";
  }
  return nullptr;
}

// Whether a copy or move member has the parameter of the one that is declared
// implicitly.
static bool HasImplicitParameter(const clang::CXXMethodDecl *method) {
  if (method->getNumParams() == 0) {
    return true;
  }
  auto type = method->getParamDecl(0)->getType();
  return type->isRValueReferenceType() ||
         (type->isLValueReferenceType() &&
          type->getPointeeType().isConstQualified() &&
          !type->getPointeeType().isVolatileQualified());
}

bool CanUseCopyOrMoveName(const clang::CXXMethodDecl *decl,
                          const std::string &name) {
  const auto *record = decl->getParent();
  bool prefers_decl = HasImplicitParameter(decl);
  // Of several, the one for constant objects has the name.
  bool is_only_member =
      llvm::count_if(record->methods(), [&](const clang::CXXMethodDecl *other) {
        const char *other_name = GetCopyOrMoveName(other);
        return !other->isDeleted() && other_name && other_name == name &&
               (!prefers_decl || HasImplicitParameter(other));
      }) == 1;
  return is_only_member && !HasMethodNamed(record, name);
}

static bool IsTranslatedCopyAssignment(const clang::CXXMethodDecl *method);

static bool IsTranslatedMoveAssignment(const clang::CXXMethodDecl *method);

static bool IsTranslatedSpecialMember(const clang::CXXMethodDecl *method) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
    if (ctor->isDefaultConstructor()) {
      return !ctor->getParent()->isUnion() &&
             IsConvertibleDefaultConstructor(ctor);
    }
    return IsConvertibleCopyOrMoveConstructor(ctor);
  }
  return method->isCopyAssignmentOperator()
             ? IsTranslatedCopyAssignment(method)
             : IsTranslatedMoveAssignment(method);
}

static bool IsUserWrittenMember(const clang::CXXMethodDecl *method) {
  if (!method->isUserProvided() || !IsUserDefinedDecl(method)) {
    return false;
  }
  auto *definition = method->getDefinition();
  return !definition || !definition->isDefaulted();
}

// Whether the class and all its subobjects are copied by constructors that are
// trivial and that nobody declared. Clang keeps track of it, which avoids walks
// through deep hierarchies.
static bool HasOnlyImplicitTrivialCopies(const clang::CXXRecordDecl *decl) {
  return decl->hasTrivialCopyConstructor() &&
         decl->hasSimpleCopyConstructor() &&
         !decl->needsOverloadResolutionForCopyConstructor();
}

// A record may hold objects of its own type through a library type, e.g.,
// struct Node { std::vector<Node> children; }.
static bool HasUserCopyConstructor(
    const clang::RecordDecl *decl,
    llvm::SmallPtrSetImpl<const clang::RecordDecl *> &visited) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || !cxx->hasDefinition() || HasOnlyImplicitTrivialCopies(cxx) ||
      !visited.insert(cxx->getCanonicalDecl()).second) {
    return false;
  }
  auto has = [&](clang::QualType type) {
    auto *record = type->getBaseElementTypeUnsafe()->getAsRecordDecl();
    return record && HasUserCopyConstructor(record, visited);
  };
  // The copy of an object doesn't copy its virtual table pointer, as the
  // source may be the base of an object of a derived class.
  if (UsesVTable(cxx) || cxx->getNumVBases() != 0) {
    return true;
  }
  // A library type, such as std::vector<T>, copies the objects of its type
  // arguments, unless it only refers to them, as a std::reference_wrapper<T>.
  if (!IsUserDefinedDecl(cxx)) {
    if (cxx->isTriviallyCopyable()) {
      return false;
    }
    auto *spec = clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(cxx);
    return spec && llvm::any_of(spec->getTemplateArgs().asArray(),
                                [&](const clang::TemplateArgument &arg) {
                                  return arg.getKind() ==
                                             clang::TemplateArgument::Type &&
                                         has(arg.getAsType());
                                });
  }
  return llvm::any_of(cxx->ctors(),
                      [](const clang::CXXConstructorDecl *ctor) {
                        return ctor->isCopyConstructor() &&
                               IsUserWrittenMember(ctor);
                      }) ||
         llvm::any_of(cxx->bases(),
                      [&](const auto &base) { return has(base.getType()); }) ||
         llvm::any_of(cxx->fields(), [&](const clang::FieldDecl *field) {
           return has(field->getType());
         });
}

bool HasUserCopyConstructor(const clang::RecordDecl *decl) {
  llvm::SmallPtrSet<const clang::RecordDecl *, 8> visited;
  return HasUserCopyConstructor(decl, visited);
}

// Whether an assignment operator returns what those of the traits do.
static bool ReturnsAssignedObject(const clang::CXXMethodDecl *method) {
  auto type = method->getReturnType();
  return type->isLValueReferenceType() &&
         !type->getPointeeType().isConstQualified();
}

const RecordTrait *GetRecordTrait(const clang::CXXMethodDecl *method) {
  method = method->getCanonicalDecl();
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(method)) {
    return IsConvertedDestructor(dtor) &&
                   !IsAbstractUserClass(dtor->getParent())
               ? &kDestructible
               : nullptr;
  }
  if (clang::isa<clang::CXXConstructorDecl>(method) ||
      method->isExplicitObjectMemberFunction()) {
    return nullptr;
  }
  const char *name = GetCopyOrMoveName(method);
  if (!name || method->isDeleted() || method->isVirtual() ||
      !CanUseCopyOrMoveName(method, name) ||
      (!IsUserWrittenMember(method) && !IsTranslatedSpecialMember(method))) {
    return nullptr;
  }
  if (!ReturnsAssignedObject(method)) {
    return nullptr;
  }
  auto param = method->getParamDecl(0)->getType();
  bool is_copy = method->isCopyAssignmentOperator();
  if (!param->isReferenceType() ||
      param.getNonReferenceType().isConstQualified() != is_copy) {
    return nullptr;
  }
  return is_copy ? &kCopyAssignable : &kMoveAssignable;
}

static bool IsSpecialConstructor(const clang::CXXConstructorDecl *ctor) {
  ctor = clang::cast<clang::CXXConstructorDecl>(ctor->getCanonicalDecl());
  if (!GetCopyOrMoveName(ctor) || ctor->isDeleted() ||
      (!IsUserWrittenMember(ctor) && !IsTranslatedSpecialMember(ctor))) {
    return false;
  }
  // The methods of the traits aren't variadic. Without a parameter, a
  // constructor can't use the arguments.
  if (ctor->isVariadic() && ctor->getNumParams() != 0) {
    return false;
  }
  if (ctor->isDefaultConstructor()) {
    return true;
  }
  auto param = ctor->getParamDecl(0)->getType();
  return param->isReferenceType() &&
         param.getNonReferenceType().isConstQualified() ==
             ctor->isCopyConstructor();
}

static bool HasInitMethod(const clang::CXXConstructorDecl *ctor) {
  if (IsSpecialConstructor(ctor)) {
    return true;
  }
  if (ctor->isDeleted() || ctor->isVariadic() || ctor->getNumParams() == 0) {
    return false;
  }
  auto *record = ctor->getParent();
  return IsUserDefinedDecl(record) && !record->isLambda() &&
         !IsAbstractUserClass(record) && !record->isDependentContext() &&
         !record->isUnion();
}

bool IsDerivedCopyOrMove(const clang::CXXMethodDecl *method) {
  return !method->isUserProvided() && GetRecordTrait(method);
}

std::vector<const char *> GetDerivedCopyOrMoves(const clang::RecordDecl *decl) {
  std::vector<const char *> methods;
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
    for (auto *method : cxx->methods()) {
      if (IsDerivedCopyOrMove(method)) {
        methods.push_back(GetRecordTrait(method)->method);
      }
    }
  }
  return methods;
}

bool IsUserDefinedCopyConstructor(const clang::CXXConstructorDecl *ctor) {
  return ctor->isCopyConstructor() && ctor->isUserProvided() &&
         IsUserDefinedDecl(ctor);
}

bool IsConvertibleCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  return IsConvertibleCopyConstructor(ctor) ||
         IsConvertibleMoveConstructor(ctor);
}

static bool
IsConvertibleImplicitMemberParent(const clang::CXXRecordDecl *decl) {
  return IsUserDefinedDecl(decl) && !IsAbstractUserClass(decl) &&
         llvm::none_of(decl->bases(), [](const clang::CXXBaseSpecifier &base) {
           return IsAbstractUserClass(base.getType()->getAsCXXRecordDecl());
         });
}

// Whether a base, or a base of it, has a copy or move member that the user
// wrote.
static bool HasUserCopyOrMoveBases(const clang::CXXRecordDecl *decl) {
  return llvm::any_of(decl->bases(), [](const clang::CXXBaseSpecifier &base) {
    auto *record = base.getType()->getAsCXXRecordDecl();
    return !record || HasUserCopyOrMoveBases(record) ||
           llvm::any_of(record->methods(), [](auto *method) {
             auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method);
             return IsUserWrittenMember(method) &&
                    (ctor ? ctor->isCopyOrMoveConstructor()
                          : method->isCopyAssignmentOperator() ||
                                method->isMoveAssignmentOperator());
           });
  });
}

// Whether the defaulted copy and move members of decl are translated. A type
// without Clone translates them even with bases, which are traits without
// state, as long as copying or moving the bases runs no user code.
static bool IsConvertibleCopyOrMoveParent(const clang::CXXRecordDecl *decl) {
  return IsConvertibleImplicitMemberParent(decl) ||
         (IsUserDefinedDecl(decl) && !IsAbstractUserClass(decl) &&
          HasUserCopyConstructor(decl) && !HasUserCopyOrMoveBases(decl));
}

bool IsConvertibleCopyConstructor(const clang::CXXConstructorDecl *ctor) {
  if (!ctor->isCopyConstructor() || ctor->isDeleted()) {
    return false;
  }
  return IsUserDefinedCopyConstructor(ctor) ||
         (!ctor->isUserProvided() &&
          IsConvertibleCopyOrMoveParent(ctor->getParent()) &&
          HasUserCopyConstructor(ctor->getParent()));
}

bool IsConvertibleDefaultConstructor(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  return ctor->isDefaultConstructor() && !ctor->isUserProvided() &&
         !ctor->isDeleted() && IsUserDefinedDecl(parent) &&
         !IsAbstractUserClass(parent) && !ctor->isTrivial();
}

// Whether moving a field of decl isn't a copy: the field is a record with a
// move_from method, or a library type that moves its contents (e.g.,
// std::deque).
static bool HasFieldWithMoveFrom(const clang::RecordDecl *decl) {
  return llvm::any_of(GetAllFields(decl), [](const clang::FieldDecl *field) {
    auto *record =
        field->getType()->getBaseElementTypeUnsafe()->getAsCXXRecordDecl();
    if (!record) {
      return false;
    }
    if (!IsUserDefinedDecl(record)) {
      return !record->hasTrivialMoveConstructor();
    }
    return HasMoveFromConstructor(record);
  });
}

// Whether a defaulted move constructor of decl isn't a copy by Clone.
static bool NeedsDefaultedMoveConstructor(const clang::CXXRecordDecl *decl) {
  return !HasDefaultedCopyConstructor(decl) || HasFieldWithMoveFrom(decl) ||
         HasUserCopyConstructor(decl);
}

bool IsConvertibleMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  if (!ctor->isMoveConstructor() || ctor->isDeleted()) {
    return false;
  }
  if (ctor->isUserProvided()) {
    return IsConvertibleImplicitMemberParent(parent);
  }
  return IsConvertibleCopyOrMoveParent(parent) &&
         NeedsDefaultedMoveConstructor(parent);
}

bool MovesRuleArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg,
                  TranslationRule::Access access) {
  auto param_type = GetParamType(expr, arg_idx);
  bool moved = access == TranslationRule::Access::kTake ||
               (access == TranslationRule::Access::kMove && param_type &&
                (*param_type)->isRValueReferenceType());
  return moved && !clang::isa<clang::MaterializeTemporaryExpr>(arg);
}

static bool IsOneArgumentConstructor(const clang::CXXConstructorDecl *ctor) {
  return !ctor->isCopyOrMoveConstructor() && !ctor->isImplicit() &&
         !ctor->isDeleted() && ctor->hasBody() && ctor->getNumParams() == 1 &&
         ctor->isConvertingConstructor(/*AllowExplicit=*/true);
}

void ForEachConvertingConstructor(
    clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXConstructorDecl *)> fn) {
  for (auto *ctor : decl->ctors()) {
    if (IsOneArgumentConstructor(ctor)) {
      fn(ctor);
    }
  }
  for (auto *ctor : GetTemplateInstantiatedCtors(decl)) {
    if (IsOneArgumentConstructor(ctor)) {
      fn(ctor);
    }
  }
}

bool IsImplicitConversionOperator(const clang::CXXMethodDecl *method) {
  auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(method);
  return conversion && !conversion->isExplicit() && !conversion->isDeleted() &&
         conversion->hasBody() &&
         !conversion->getConversionType()->isReferenceType();
}

bool HasImplicitConversions(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || !IsUserDefinedDecl(cxx)) {
    return false;
  }
  bool found = false;
  ForEachConvertingConstructor(
      const_cast<clang::CXXRecordDecl *>(cxx),
      [&](clang::CXXConstructorDecl *) { found = true; });
  ForEachMethod(cxx, [&](clang::CXXMethodDecl *method) {
    found = found || IsImplicitConversionOperator(method);
  });
  return found;
}

bool HasMoveFromConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return cxx && llvm::any_of(cxx->ctors(), [](auto *ctor) {
           return IsConvertibleMoveConstructor(ctor) &&
                  CanUseCopyOrMoveName(ctor, "move_from");
         });
}

bool MovesFromArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg) {
  auto param_type = GetParamType(expr, arg_idx);
  return param_type && (*param_type)->isRValueReferenceType() &&
         !(*param_type)->getPointeeType().isConstQualified() &&
         !clang::isa<clang::MaterializeTemporaryExpr>(arg);
}

// Whether move assigning a field of decl isn't a copy: the field is a record
// with a move_assign method, or a library type that moves its contents.
static bool HasFieldWithMoveAssign(const clang::RecordDecl *decl) {
  return llvm::any_of(GetAllFields(decl), [](const clang::FieldDecl *field) {
    auto *record =
        field->getType()->getBaseElementTypeUnsafe()->getAsCXXRecordDecl();
    if (!record) {
      return false;
    }
    if (!IsUserDefinedDecl(record)) {
      return !record->hasTrivialMoveAssignment();
    }
    // The copy assignment also moves the objects of a class without another.
    bool has_move = llvm::any_of(record->methods(), [](auto *method) {
      return method->isMoveAssignmentOperator() && !method->isDeleted();
    });
    return llvm::any_of(record->methods(), [&](auto *method) {
      return IsTranslatedMoveAssignment(method) ||
             (!has_move && method->isUserProvided() &&
              IsTranslatedCopyAssignment(method));
    });
  });
}

// Whether a defaulted move assignment of decl isn't a copy assignment.
static bool NeedsDefaultedMoveAssignment(const clang::CXXRecordDecl *decl) {
  return !decl->canPassInRegisters() || !HasDefaultedCopyAssignment(decl) ||
         !HasCallableCopyConstructor(decl) || HasFieldWithMoveAssign(decl);
}

bool IsConvertibleMoveAssignment(const clang::CXXMethodDecl *method) {
  auto *parent = method->getParent();
  if (!method->isMoveAssignmentOperator() || method->isUserProvided() ||
      method->isDeleted() || !IsConvertibleCopyOrMoveParent(parent)) {
    return false;
  }
  return NeedsDefaultedMoveAssignment(parent);
}

static bool IsTranslatedMoveAssignment(const clang::CXXMethodDecl *method) {
  if (!method->isMoveAssignmentOperator() || method->isDeleted() ||
      method->isVirtual()) {
    return false;
  }
  return (method->isUserProvided() && IsUserDefinedDecl(method) &&
          method->hasBody()) ||
         IsConvertibleMoveAssignment(method);
}

static bool IsTranslatedCopyAssignment(const clang::CXXMethodDecl *method) {
  if (!method->isCopyAssignmentOperator() || method->isDeleted() ||
      method->isVirtual()) {
    return false;
  }
  return (method->isUserProvided() && IsUserDefinedDecl(method) &&
          method->hasBody()) ||
         IsConvertibleCopyAssignment(method);
}

bool HasCopyAssignOperator(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return cxx && llvm::any_of(cxx->methods(), [](auto *method) {
           return IsTranslatedCopyAssignment(method) &&
                  CanUseCopyOrMoveName(method, "copy_assign");
         });
}

bool HasMoveAssignOperator(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return cxx && llvm::any_of(cxx->methods(), [](auto *method) {
           return IsTranslatedMoveAssignment(method) &&
                  CanUseCopyOrMoveName(method, "move_assign");
         });
}

// Whether a defaulted copy assignment of decl isn't an assignment of a clone
// of the source, which runs the copy constructors of the record and of its
// fields: when the record has a copy constructor or none that can be called, or
// a field (or element of an array field) has a copy assignment operator.
static bool NeedsDefaultedCopyAssignment(const clang::CXXRecordDecl *decl) {
  return !decl->canPassInRegisters() || GetUserDefinedCopyConstructor(decl) ||
         !HasCallableCopyConstructor(decl) ||
         llvm::any_of(GetAllFields(decl), [](const clang::FieldDecl *field) {
           auto *record =
               field->getType()->getBaseElementTypeUnsafe()->getAsRecordDecl();
           return record && HasCopyAssignOperator(record);
         });
}

bool IsConvertibleCopyAssignment(const clang::CXXMethodDecl *method) {
  auto *parent = method->getParent();
  if (!method->isCopyAssignmentOperator() || method->isUserProvided() ||
      method->isDeleted() || (!method->hasBody() && !method->isTrivial()) ||
      !IsConvertibleCopyOrMoveParent(parent)) {
    return false;
  }
  return NeedsDefaultedCopyAssignment(parent);
}

bool IsConvertibleImplicitMember(const clang::CXXMethodDecl *method) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
    return IsConvertibleMoveConstructor(ctor) ||
           (!ctor->isUserProvided() && (IsConvertibleCopyConstructor(ctor) ||
                                        IsConvertibleDefaultConstructor(ctor)));
  }
  return IsConvertibleMoveAssignment(method) ||
         IsConvertibleCopyAssignment(method);
}

bool IsConvertedConstructor(const clang::CXXConstructorDecl *decl) {
  // isOutOfLine also holds for the instantiation of one whose template is
  // defined outside of the class.
  if ((decl->getLexicalDeclContext() != decl->getDeclContext() &&
       !decl->getPrimaryTemplate()) ||
      (decl->isImplicit() && !IsConvertibleImplicitMember(decl) &&
       !decl->isInheritingConstructor())) {
    return false;
  }
  return !decl->isCopyOrMoveConstructor() || decl->isUserProvided() ||
         decl->hasBody();
}

bool IsDefaultedMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  return ctor->isMoveConstructor() && !ctor->isUserProvided() &&
         IsUserDefinedDecl(ctor->getParent());
}

clang::CXXConstructorDecl *
GetUserDefinedCopyConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return nullptr;
  }
  for (auto *ctor : cxx->ctors()) {
    if (IsUserDefinedCopyConstructor(ctor) && ctor->getDefinition()) {
      return ctor;
    }
  }
  return nullptr;
}

bool HasDefaultedCopyConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return true;
  }
  for (const auto *ctor : cxx->ctors()) {
    if (ctor->isCopyConstructor() && ctor->isUserProvided()) {
      return false;
    }
  }
  return HasCallableCopyConstructor(cxx);
}

clang::Expr *IgnoreCastsOfSameClass(clang::Expr *expr) {
  while (auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(expr)) {
    if (cast->getCastKind() == clang::CK_DerivedToBase ||
        cast->getCastKind() == clang::CK_UncheckedDerivedToBase) {
      break;
    }
    expr = cast->getSubExpr();
  }
  return expr;
}

bool IsTriviallyCopyable(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return true;
  }
  return cxx->isTriviallyCopyable();
}

bool IsTriviallyCopyableButDeleted(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return cxx && cxx->isTriviallyCopyable() && !HasCallableCopyConstructor(cxx);
}

bool RecordHasOnlyReferenceFields(const clang::RecordDecl *decl) {
  for (auto *field : GetAllFields(decl)) {
    if (!field->getType()->isReferenceType()) {
      return false;
    }
  }
  return true;
}

bool HasDefaultedCopyAssignment(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return true;
  }
  for (const auto *method : cxx->methods()) {
    if (method->isCopyAssignmentOperator()) {
      return !method->isUserProvided() && !method->isDeleted();
    }
  }
  return true;
}

bool HasCallableCopyConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || HasOnlyImplicitTrivialCopies(cxx)) {
    return true;
  }
  if (cxx->hasUserDeclaredCopyConstructor()) {
    return std::ranges::any_of(cxx->ctors(), [](const auto *ctor) {
      return ctor->isCopyConstructor() && !ctor->isDeleted() &&
             (ctor->getDefinition() || ctor->isTrivial());
    });
  }
  if (cxx->defaultedCopyConstructorIsDeleted() ||
      std::ranges::any_of(cxx->ctors(), [](const auto *ctor) {
        return ctor->isCopyConstructor() && ctor->isDeleted();
      })) {
    return false;
  }
  auto &ctx = cxx->getASTContext();
  return std::ranges::all_of(GetAllFields(cxx), [&](const clang::FieldDecl *f) {
    auto *record = ctx.getBaseElementType(f->getType())->getAsCXXRecordDecl();
    return !record || !IsUserDefinedDecl(record) ||
           HasCallableCopyConstructor(record);
  });
}

bool IsRValueConvertingConstructor(const clang::CXXConstructorDecl *ctor) {
  return !ctor->isCopyOrMoveConstructor() &&
         !IsUserDefinedDecl(ctor->getParent()) &&
         ctor->isConvertingConstructor(false) && ctor->getNumParams() == 1 &&
         ctor->getParamDecl(0)->getType()->isRValueReferenceType();
}

bool MethodNeedsMutableReceiver(const clang::CXXMethodDecl *method) {
  return !method->isConst();
}

bool IsPassThroughConstructor(const clang::CXXConstructorDecl *ctor) {
  return !IsConvertibleCopyOrMoveConstructor(ctor) &&
         (ctor->isCopyOrMoveConstructor() ||
          IsRValueConvertingConstructor(ctor));
}

bool UsesReturnSlot(clang::QualType type) {
  auto *record = type->getAsCXXRecordDecl();
  if (!record || !record->hasDefinition() || record->isLambda()) {
    return false;
  }
  if (IsUserDefinedDecl(record)) {
    return !record->canPassInRegisters();
  }
  auto *traits = RuleRegistry::GetMappedTypeTraits(record);
  return traits && !llvm::is_contained(*traits, kTriviallyCopyable.name);
}

namespace {
// Finds uses of the address of an object, other than to access its members.
class AddressOfThisFinder
    : public clang::RecursiveASTVisitor<AddressOfThisFinder> {
public:
  bool VisitMemberExpr(clang::MemberExpr *expr) {
    member_bases_.insert(expr->getBase()->IgnoreParenImpCasts());
    return true;
  }

  bool VisitCXXThisExpr(clang::CXXThisExpr *expr) {
    found = !member_bases_.contains(expr);
    return !found;
  }

  bool found = false;

private:
  llvm::DenseSet<const clang::Expr *> member_bases_;
};
} // namespace

// Whether a constructor may keep the address of the object elsewhere.
static bool ConstructorUsesAddress(const clang::CXXRecordDecl *record) {
  for (auto *ctor : record->ctors()) {
    auto *definition = clang::dyn_cast_or_null<clang::CXXConstructorDecl>(
        ctor->getDefinition());
    if (!definition || !definition->isUserProvided()) {
      continue;
    }
    AddressOfThisFinder finder;
    finder.TraverseDecl(const_cast<clang::CXXConstructorDecl *>(definition));
    if (finder.found) {
      return true;
    }
  }
  return false;
}

bool MayHoldOwnAddress(clang::QualType type) {
  if (type->isArrayType()) {
    type = clang::QualType(type->getBaseElementTypeUnsafe(), 0);
  }
  auto *record = type->getAsCXXRecordDecl();
  if (!record || !record->hasDefinition() || !IsUserDefinedDecl(record) ||
      record->isLambda()) {
    return false;
  }
  if (record->getNumVBases() != 0) {
    return true;
  }
  auto has_address = [](const clang::FieldDecl *field) {
    auto type = field->getType();
    if (type->isArrayType()) {
      // An object of any type may be constructed in an array of bytes.
      auto *elem = type->getBaseElementTypeUnsafe();
      return elem->isStdByteType() ||
             elem->isSpecificBuiltinType(clang::BuiltinType::UChar) ||
             elem->isAnyPointerType() ||
             (elem->isCharType() && field->hasAttr<clang::AlignedAttr>());
    }
    auto *storage = type->getAsCXXRecordDecl();
    return type->isAnyPointerType() || type->isReferenceType() ||
           (storage && IsAlignedStorage(storage));
  };
  bool has_ctor = record->hasInClassInitializer() ||
                  llvm::any_of(record->decls(), [](const clang::Decl *decl) {
                    auto *ctor =
                        clang::dyn_cast_or_null<clang::CXXConstructorDecl>(
                            decl->getAsFunction());
                    return ctor && ctor->isUserProvided();
                  });
  if (has_ctor && (llvm::any_of(record->fields(), has_address) ||
                   ConstructorUsesAddress(record->getDefinition()))) {
    return true;
  }
  return llvm::any_of(record->bases(),
                      [](const auto &base) {
                        return MayHoldOwnAddress(base.getType());
                      }) ||
         llvm::any_of(record->fields(), [](const auto *field) {
           return MayHoldOwnAddress(field->getType());
         });
}

bool IsPairInPlace(const clang::FunctionDecl *function) {
  if (!function->getIdentifier()) {
    return false;
  }
  auto *space =
      clang::dyn_cast<clang::NamespaceDecl>(function->getDeclContext());
  return function->getName() == "__cpp2rust_pair_in_place" ||
         (function->getName() == "pair_in_place" && space &&
          space->getName() == "cpp2rust_library");
}

bool RequirementBuildsInStorage(const clang::FunctionDecl *method) {
  auto *body = clang::cast<clang::CompoundStmt>(method->getBody());
  return clang::isa<clang::DeclStmt>(body->body_front());
}

bool IsReturnSlotCall(const clang::Expr *expr) {
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  if (!call || !call->isPRValue()) {
    return false;
  }
  if (auto *callee = call->getDirectCallee();
      callee && RuleRegistry::GetEnclosingRequirement(callee)) {
    return RequirementBuildsInStorage(callee);
  }
  if (!UsesReturnSlot(call->getType())) {
    return false;
  }
  auto *callee = call->getDirectCallee();
  return !callee || IsUserDefinedDecl(callee);
}

bool IsSlotRuleCall(const clang::Expr *expr) {
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  auto *callee = call ? call->getDirectCallee() : nullptr;
  return callee && call->isPRValue() && !IsUserDefinedDecl(callee) &&
         RuleRegistry::ReturnsInSlot(callee->getASTContext(), call);
}

static bool IsStorageConstructor(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  if (parent->isLambda() || !IsUserDefinedDecl(parent)) {
    return false;
  }
  if (ctor->isCopyOrMoveConstructor()) {
    return IsConvertibleCopyOrMoveConstructor(ctor);
  }
  return (ctor->isUserProvided() || IsConvertibleDefaultConstructor(ctor)) &&
         !ConstructsDefaultValue(ctor);
}

static bool IsStorageConstruct(const clang::CXXConstructExpr *expr) {
  return !expr->isElidable() && !expr->getType()->isArrayType() &&
         IsStorageConstructor(expr->getConstructor());
}

static bool IsStorageArrayConstruct(const clang::CXXConstructExpr *expr) {
  return expr->getType()->isConstantArrayType() &&
         IsStorageConstructor(expr->getConstructor());
}

std::string GetLabelName(const clang::LabelDecl *label) {
  auto name = label->getName().str();
  if (!label->isGnuLocal()) {
    return name;
  }
  const auto &src_mgr = label->getASTContext().getSourceManager();
  return std::format(
      "{}_{}", name,
      src_mgr.getFileOffset(src_mgr.getExpansionLoc(label->getBeginLoc())));
}

bool IsNullConstant(const clang::Expr *expr) {
  expr = expr->IgnoreParens();
  if (auto *cast = clang::dyn_cast<clang::CastExpr>(expr)) {
    if (cast->getCastKind() == clang::CK_NoOp && cast->isPRValue()) {
      return IsNullConstant(cast->getSubExpr());
    }
    return cast->getCastKind() == clang::CK_NullToPointer ||
           cast->getCastKind() == clang::CK_NullToMemberPointer;
  }
  return clang::isa<clang::CXXNullPtrLiteralExpr>(expr);
}

const clang::InitListExpr *GetSemanticForm(const clang::InitListExpr *list) {
  if (auto *semantic = list->getSemanticForm()) {
    return semantic;
  }
  return list;
}

bool IsStorageInitList(const clang::InitListExpr *list) {
  if (list->isTransparent() || IsInitExprOfStringLiteral(list)) {
    return false;
  }
  if (list->getType()->isConstantArrayType()) {
    return true;
  }
  auto *record = list->getType()->getAsRecordDecl();
  return record && !record->isUnion() && IsUserDefinedDecl(record);
}

namespace {
class ThisFinder : public clang::RecursiveASTVisitor<ThisFinder> {
public:
  bool VisitCXXThisExpr(clang::CXXThisExpr *) {
    found = true;
    return false;
  }

  bool found = false;
};
} // namespace

// Whether an object of type has parts with destructors that the program
// defines. The storage of others is released without their destructors.
static bool HasUserDestructor(clang::QualType type) {
  type = clang::QualType(type->getBaseElementTypeUnsafe(), 0);
  if (!TypeNeedsDestruction(type)) {
    return false;
  }
  auto *record = type->getAsCXXRecordDecl();
  if (IsUserDefinedDecl(record)) {
    return GetUserDefinedDestructor(record) ||
           llvm::any_of(GetAllFields(record), [](const auto *field) {
             return HasUserDestructor(field->getType());
           });
  }
  auto *library =
      clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(record);
  return library &&
         llvm::any_of(library->getTemplateArgs().asArray(),
                      [](const clang::TemplateArgument &arg) {
                        return arg.getKind() == clang::TemplateArgument::Type &&
                               HasUserDestructor(arg.getAsType());
                      });
}

static bool MayThrowInit(const clang::ASTContext &ctx,
                         const clang::Expr *init) {
  if (!init || !init->HasSideEffects(ctx)) {
    return false;
  }
  auto *construct =
      clang::dyn_cast<clang::CXXConstructExpr>(init->IgnoreImplicit());
  if (!construct || !ConstructsDefaultValue(construct->getConstructor())) {
    return true;
  }
  auto *ctor = clang::dyn_cast_or_null<clang::CXXConstructorDecl>(
      construct->getConstructor()->getDefinition());
  return ctor && llvm::any_of(ctor->inits(), [&](const auto *member) {
           return MayThrowInit(ctx, member->getInit());
         });
}

namespace {
// Whether an exception that an initializer throws must destroy an object that
// one before it initialized.
class UnwindFinder {
public:
  explicit UnwindFinder(const clang::ASTContext &ctx) : ctx_(ctx) {}

  void Add(clang::QualType type, const clang::Expr *init) {
    unwinds_ |= destroys_ && MayThrowInit(ctx_, init);
    destroys_ |= HasUserDestructor(type);
  }

  bool Unwinds() const { return unwinds_ && CatchesExceptions(); }

private:
  const clang::ASTContext &ctx_;
  bool destroys_ = false;
  bool unwinds_ = false;
};
} // namespace

static bool UnwindsElements(const clang::InitListExpr *list) {
  auto *record = list->getType()->getBaseElementTypeUnsafe()->getAsRecordDecl();
  if (!CatchesExceptions() || !record || list->getNumInits() == 0) {
    return false;
  }
  UnwindFinder finder(record->getASTContext());
  for (auto *init : list->inits()) {
    finder.Add(init->getType(), init);
  }
  if (list->hasArrayFiller()) {
    finder.Add(list->getInit(0)->getType(), list->getArrayFiller());
  }
  return finder.Unwinds();
}

bool IsDefaultInitWithThis(const clang::Expr *expr) {
  auto *init = clang::dyn_cast<clang::CXXDefaultInitExpr>(expr);
  if (!init) {
    return false;
  }
  ThisFinder finder;
  finder.TraverseStmt(const_cast<clang::Expr *>(init->getExpr()));
  return finder.found;
}

namespace {
class StorageTarget : public clang::ConstStmtVisitor<StorageTarget, bool> {
public:
  bool VisitStmt(const clang::Stmt *) { return false; }

  bool VisitParenExpr(const clang::ParenExpr *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitExprWithCleanups(const clang::ExprWithCleanups *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitCXXBindTemporaryExpr(const clang::CXXBindTemporaryExpr *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitCXXDefaultInitExpr(const clang::CXXDefaultInitExpr *expr) {
    return Visit(expr->getExpr());
  }

  bool VisitCastExpr(const clang::CastExpr *expr) {
    return (expr->getCastKind() == clang::CK_ConstructorConversion ||
            expr->getCastKind() == clang::CK_UserDefinedConversion ||
            (expr->getCastKind() == clang::CK_NoOp && expr->isPRValue() &&
             expr->getSubExpr()->isPRValue())) &&
           Visit(expr->getSubExpr());
  }

  bool VisitBinComma(const clang::BinaryOperator *expr) {
    return Visit(expr->getRHS());
  }

  bool VisitCoroutineSuspendExpr(const clang::CoroutineSuspendExpr *expr) {
    return Visit(expr->getResumeExpr());
  }

  bool VisitConditionalOperator(const clang::ConditionalOperator *expr) {
    return expr->isPRValue() && expr->getType()->isRecordType() &&
           (Visit(expr->getTrueExpr()) || Visit(expr->getFalseExpr()));
  }

  bool VisitCXXConstructExpr(const clang::CXXConstructExpr *expr) {
    if (expr->isElidable()) {
      return Visit(expr->getArg(0)->IgnoreImplicit());
    }
    return IsStorageConstruct(expr) || IsStorageArrayConstruct(expr) ||
           RuleRegistry::ReturnsInSlot(expr->getConstructor()->getASTContext(),
                                       expr);
  }

  bool VisitInitListExpr(const clang::InitListExpr *expr) {
    auto *list = GetSemanticForm(expr);
    if (list->isTransparent()) {
      return Visit(list->getInit(0));
    }
    if (!IsStorageInitList(list)) {
      return false;
    }
    return llvm::any_of(list->inits(),
                        [&](const clang::Expr *init) {
                          return Visit(init) || IsDefaultInitWithThis(init);
                        }) ||
           (list->hasArrayFiller() && Visit(list->getArrayFiller())) ||
           UnwindsElements(list);
  }

  bool VisitArrayInitLoopExpr(const clang::ArrayInitLoopExpr *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitCallExpr(const clang::CallExpr *expr) {
    return IsReturnSlotCall(expr) || IsSlotRuleCall(expr);
  }
};
} // namespace

bool BuildsInStorage(const clang::Expr *expr) {
  return StorageTarget().Visit(expr);
}

const clang::Expr *
GetTemporaryPlacementInitializer(const clang::ASTContext &ctx,
                                 const clang::Expr *temporary,
                                 clang::QualType type) {
  auto *init = temporary->IgnoreImplicit();
  if (!BuildsInStorage(init) ||
      !ctx.hasSameUnqualifiedType(init->getType(), type)) {
    return nullptr;
  }
  return init;
}

bool IsConvertibleCXXRecordDecl(const clang::CXXRecordDecl *decl) {
  return decl->isThisDeclarationADefinition() && !decl->isDependentContext() &&
         !decl->isInvalidDecl();
}

bool IsConvertibleCXXMethodDecl(const clang::CXXMethodDecl *decl) {
  if (auto *dtor = llvm::dyn_cast<clang::CXXDestructorDecl>(decl)) {
    return IsConvertedDestructor(dtor);
  }
  if (auto *ctor = llvm::dyn_cast<clang::CXXConstructorDecl>(decl);
      ctor && ctor->isInheritingConstructor()) {
    return ctor->hasBody();
  }
  return !decl->isImplicit() || IsComparisonOperator(decl) ||
         IsConvertibleImplicitMember(decl);
}

bool IsConvertibleFunctionDecl(const clang::FunctionDecl *decl) {
  if (IsPairInPlace(decl)) {
    return false;
  }
  return decl->hasBody() && decl->isThisDeclarationADefinition();
}

bool IsStdDecl(const clang::NamedDecl *decl, llvm::StringRef name) {
  return decl && decl->isInStdNamespace() && decl->getIdentifier() &&
         decl->getName() == name;
}

bool IsCDecl(const clang::NamedDecl *decl, llvm::StringRef name) {
  auto *function = clang::dyn_cast_or_null<clang::FunctionDecl>(decl);
  return function && function->isExternC() && function->getIdentifier() &&
         function->getName() == name;
}

bool IsNullFunctionPointer(const clang::CastExpr *cast) {
  auto *expr = cast->getSubExpr()->IgnoreParens();
  auto *inner = clang::dyn_cast<clang::CastExpr>(expr);
  return cast->getType()->isFunctionPointerType() && inner &&
         inner->getCastKind() == clang::CK_NullToPointer;
}

bool IsLiteral(const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  return clang::isa<clang::IntegerLiteral, clang::FloatingLiteral,
                    clang::StringLiteral, clang::CharacterLiteral,
                    clang::CXXBoolLiteralExpr, clang::FixedPointLiteral,
                    clang::ImaginaryLiteral>(expr);
}

bool IsInitExprOfStringLiteral(const clang::InitListExpr *expr) {
  auto type = expr->getType();
  return expr->getNumInits() == 1 && type->isArrayType() &&
         type->getArrayElementTypeNoTypeQual()->isCharType() &&
         clang::isa<clang::StringLiteral>(
             expr->getInit(0)->IgnoreParenImpCasts());
}

std::vector<clang::CXXConstructorDecl *>
GetTemplateInstantiatedCtors(clang::CXXRecordDecl *decl) {
  std::vector<clang::CXXConstructorDecl *> out;
  ForEachTemplateInstantiation(decl, [&](clang::CXXMethodDecl *method) {
    if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
      out.push_back(ctor);
    }
  });
  return out;
}

unsigned GetNumberOfConvertingCtors(clang::CXXRecordDecl *decl) {
  return llvm::count_if(decl->ctors(),
                        [](const clang::CXXConstructorDecl *c) {
                          return !c->isCopyOrMoveConstructor() &&
                                 !c->isImplicit();
                        }) +
         GetTemplateInstantiatedCtors(decl).size();
}

unsigned GetCtorIndex(clang::CXXConstructorDecl *ctor) {
  static std::unordered_map<std::string, std::vector<std::string>>
      index_per_record;
  auto &vec = index_per_record[GetID(ctor->getParent())];
  auto id = GetID(ctor);

  auto it = std::find(vec.begin(), vec.end(), id);
  if (it == vec.end()) {
    vec.push_back(id);
    return vec.size();
  }
  return static_cast<unsigned>(std::distance(vec.begin(), it) + 1);
}

const RecordTrait *GetMethodTrait(const clang::FunctionDecl *decl) {
  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(decl);
  return method ? GetRecordTrait(method) : nullptr;
}

bool IsReferenceToObject(clang::QualType type) {
  if (!type->isReferenceType()) {
    return false;
  }
  auto pointee = type->getPointeeType();
  auto *record = pointee->getAsCXXRecordDecl();
  return !pointee->isFunctionType() && !pointee->isArrayType() &&
         !IsVaListType(pointee) && !(record && IsAbstractUserClass(record));
}

std::optional<std::string> GetInitMethod(const clang::FunctionDecl *decl) {
  auto *ctor = clang::dyn_cast_or_null<clang::CXXConstructorDecl>(decl);
  if (!ctor || !HasInitMethod(ctor)) {
    return std::nullopt;
  }
  auto *inherited = ctor->isInheritingConstructor()
                        ? ctor->getInheritedConstructor().getConstructor()
                        : ctor;
  if (inherited->getPrimaryTemplate()) {
    return std::format(
        "constructor_{}_{}", GetDeclaredCtorIndex(ctor),
        GetCtorIndex(const_cast<clang::CXXConstructorDecl *>(ctor)));
  }
  return std::format("constructor_{}", GetDeclaredCtorIndex(ctor));
}

clang::CXXConstructorDecl *
GetConvertedCopyOrMoveConstructor(const clang::CXXRecordDecl *decl,
                                  bool is_move) {
  clang::CXXConstructorDecl *copy = nullptr;
  for (auto *ctor : decl->ctors()) {
    if (is_move && IsConvertibleMoveConstructor(ctor)) {
      return ctor;
    }
    if (!copy && IsConvertibleCopyConstructor(ctor)) {
      copy = ctor;
    }
  }
  return copy;
}

unsigned GetDeclaredCtorIndex(const clang::CXXConstructorDecl *ctor) {
  const clang::Decl *target = ctor->getCanonicalDecl();
  if (auto *tmpl = ctor->getPrimaryTemplate()) {
    target = tmpl->getCanonicalDecl();
  }
  unsigned declared = 0;
  for (auto *decl : ctor->getParent()->decls()) {
    if (decl->isImplicit()) {
      continue;
    }
    auto *templated = decl;
    if (auto *tmpl = clang::dyn_cast<clang::FunctionTemplateDecl>(decl)) {
      templated = tmpl->getTemplatedDecl();
    }
    if (!clang::isa<clang::CXXConstructorDecl>(templated)) {
      continue;
    }
    ++declared;
    if (decl->getCanonicalDecl() == target) {
      return declared;
    }
  }
  // The constructors that a class inherits are declared when they are used, so
  // they are numbered as in the base.
  if (auto inherited = ctor->getInheritedConstructor()) {
    return declared + 3 + GetDeclaredCtorIndex(inherited.getConstructor());
  }
  if (ctor->isDefaultConstructor()) {
    return declared + 1;
  }
  return declared + (ctor->isCopyConstructor() ? 2 : 3);
}

clang::CXXConstructorDecl *
GetUserDefinedDefaultConstructor(const clang::CXXRecordDecl *decl) {
  for (auto c : decl->ctors()) {
    if (c->isUserProvided() && c->isDefaultConstructor() && c->hasBody() &&
        std::ranges::all_of(c->parameters(), HasUsableDefaultArg)) {
      return c;
    }
  }
  return nullptr;
}

clang::CXXConstructorDecl *
GetConvertedDefaultConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || cxx->isUnion()) {
    return nullptr;
  }
  if (auto *ctor = GetUserDefinedDefaultConstructor(cxx)) {
    return ctor;
  }
  for (auto *ctor : cxx->ctors()) {
    if (IsConvertibleDefaultConstructor(ctor)) {
      return ctor;
    }
  }
  return nullptr;
}

bool HasUsableDefaultArg(const clang::ParmVarDecl *param) {
  return param->hasDefaultArg() && !param->hasUninstantiatedDefaultArg();
}

std::string GetFileName(const clang::Decl *decl) {
  // The declaration may begin with a macro, which has no file.
  const auto &src_mgr = decl->getASTContext().getSourceManager();
  const auto file_name =
      src_mgr.getFilename(src_mgr.getExpansionLoc(decl->getBeginLoc()));
  const std::filesystem::path file_path(file_name.begin(), file_name.end());
  return std::filesystem::exists(file_path)
             ? std::filesystem::canonical(file_path).string()
             : file_path.string();
}

unsigned GetLineNumber(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  const auto loc = decl->getLocation();
  return src_mgr.getPresumedLineNumber(loc);
}

unsigned GetColumnNumber(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  const auto loc = decl->getLocation();
  return src_mgr.getPresumedColumnNumber(loc);
}

unsigned GetArraySize(clang::QualType array_type) {
  assert(array_type->isArrayType());
  auto constant_array_ty = clang::dyn_cast<clang::ConstantArrayType>(
      array_type->getAsArrayTypeUnsafe());
  assert(constant_array_ty);
  return constant_array_ty->getSize().getZExtValue();
}

namespace {
// Finds the functions with internal linkage of headers that use a variable that
// each file has its own of.
class FileStateFinder : public clang::RecursiveASTVisitor<FileStateFinder> {
public:
  static void Clear() { known_.clear(); }

  // Whether decl is a variable or a function of a header that is a different
  // one in each file, in a way that a program can tell. Other functions with
  // internal linkage are translated once.
  static bool IsPerFile(const clang::NamedDecl *decl) {
    if (decl->getFormalLinkage() != clang::Linkage::Internal ||
        IsInMainFile(decl) || !IsUserDefinedDecl(decl)) {
      return false;
    }
    if (clang::isa<clang::VarDecl>(decl)) {
      return true;
    }
    auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
    if (!function) {
      return false;
    }
    auto *canonical = function->getCanonicalDecl();
    if (auto it = known_.find(canonical); it != known_.end()) {
      return it->second;
    }
    FileStateFinder finder;
    finder.pending_.push_back(function);
    while (!finder.found_ && !finder.pending_.empty()) {
      auto *next = finder.pending_.back();
      finder.pending_.pop_back();
      if (finder.seen_.insert(next->getCanonicalDecl()).second &&
          next->hasBody()) {
        finder.TraverseStmt(next->getBody());
      }
    }
    return known_[canonical] = finder.found_;
  }

  bool shouldVisitImplicitCode() const { return true; }

  bool VisitVarDecl(clang::VarDecl *decl) {
    found_ |= decl->isStaticLocal() && !IsConstant(decl);
    return !found_;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    if (auto *var = clang::dyn_cast<clang::VarDecl>(expr->getDecl())) {
      found_ |= !IsConstant(var) && IsPerFile(var);
    } else if (auto *function =
                   clang::dyn_cast<clang::FunctionDecl>(expr->getDecl());
               function &&
               function->getFormalLinkage() == clang::Linkage::Internal &&
               !IsInMainFile(function)) {
      pending_.push_back(function);
    }
    return !found_;
  }

private:
  static bool IsConstant(const clang::VarDecl *var) {
    return var->getType().isConstQualified() &&
           HasConstantEvaluatedInit(var->getASTContext(), var);
  }

  std::vector<const clang::FunctionDecl *> pending_;
  std::unordered_set<const clang::FunctionDecl *> seen_;
  bool found_ = false;

  // The results of IsPerFile for functions.
  static inline std::unordered_map<const clang::FunctionDecl *, bool> known_;
};
} // namespace

// The file that decl belongs to, if each file has its own.
static std::string GetFileOfDecl(const clang::Decl *decl) {
  while (decl) {
    if (auto *named = clang::dyn_cast<clang::NamedDecl>(decl);
        named && clang::isa<clang::VarDecl, clang::FunctionDecl>(decl) &&
        FileStateFinder::IsPerFile(named)) {
      const auto &src_mgr = decl->getASTContext().getSourceManager();
      auto main = src_mgr.getFileEntryRefForID(src_mgr.getMainFileID());
      return main ? '@' + main->getName().str() : "";
    }
    auto *context = decl->getDeclContext();
    if (!context || context->isTranslationUnit()) {
      break;
    }
    decl = clang::cast<clang::Decl>(context);
  }
  return "";
}

static std::string GetLocationID(const clang::Decl *decl) {
  auto id = std::format("{}:{}:{}", GetFileName(decl), GetLineNumber(decl),
                        GetColumnNumber(decl));
  if (auto loc = decl->getLocation(); loc.isMacroID()) {
    const auto &src_mgr = decl->getASTContext().getSourceManager();
    id += std::format(":{}:{}", src_mgr.getSpellingLineNumber(loc),
                      src_mgr.getSpellingColumnNumber(loc));
    // The place of a name that ## makes depends on the names made before.
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl)) {
      id += ':' + function->getNameAsString();
    }
  }
  // They have no place of their own.
  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && var->getIdentifier() &&
      var->getName().starts_with(kTemplateObjectPrefix)) {
    id += ':' + var->getNameAsString();
  }
  return id + GetFileOfDecl(decl);
}

// The names of the functions and types that declare a type or variable, which
// differ if the file is included more than once, with other macros.
static std::string GetContextID(const clang::Decl *decl) {
  std::string id;
  if (!clang::isa<clang::TagDecl, clang::VarDecl>(decl) ||
      clang::isa<clang::ParmVarDecl>(decl)) {
    return id;
  }
  for (auto *context = decl->getDeclContext();
       context->isFunctionOrMethod() || context->isRecord();
       context = context->getParent()) {
    if (auto *named = clang::dyn_cast<clang::NamedDecl>(context)) {
      id += ':' + named->getNameAsString();
    }
  }
  return id;
}

static std::string GetParamSignature(const clang::Decl *decl) {
  std::string args;
  if (auto fdecl = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    for (unsigned i = 0; i < fdecl->getNumParams(); ++i) {
      args += fdecl->getParamDecl(i)->getType().getAsString();
    }
    if (const auto *targs = fdecl->getTemplateSpecializationArgs()) {
      llvm::raw_string_ostream os(args);
      clang::printTemplateArgumentList(
          os, targs->asArray(), fdecl->getASTContext().getPrintingPolicy());
    }
  }
  return args;
}

static clang::MangleContext *mangle_context = nullptr;

void SetMangleContext(clang::MangleContext *context) {
  mangle_context = context;
}

void ForgetDeclarations() {
  ResetBaseFields();
  hierarchies.cache.clear();
  FileStateFinder::Clear();
}

clang::MangleContext *GetMangleContext() { return mangle_context; }

static std::string GetMangledName(const clang::Decl *decl) {
  assert(mangle_context);
  auto *named = clang::cast<clang::NamedDecl>(decl);
  std::string suffix;
  if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    suffix = GetVersionSuffix(function);
  }
  if (!mangle_context->shouldMangleDeclName(named)) {
    return named->getNameAsString() + suffix;
  }
  clang::GlobalDecl global;
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(decl)) {
    global = clang::GlobalDecl(ctor, clang::Ctor_Complete);
  } else if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(decl)) {
    global = clang::GlobalDecl(dtor, clang::Dtor_Complete);
  } else {
    global = clang::GlobalDecl(named);
  }
  std::string name;
  llvm::raw_string_ostream os(name);
  mangle_context->mangleName(global, os);
  return name + suffix;
}

static std::string
GetMangledTypeName(const clang::ClassTemplateSpecializationDecl *decl) {
  assert(mangle_context);
  std::string name;
  llvm::raw_string_ostream os(name);
  mangle_context->mangleCanonicalTypeName(
      decl->getASTContext().getCanonicalTagType(decl), os);
  return name;
}

static std::string GetLexicalSpecializationID(const clang::Decl *decl) {
  std::string id;
  if (const auto *var =
          clang::dyn_cast<clang::VarTemplateSpecializationDecl>(decl)) {
    id += GetMangledName(var);
  }
  if (const auto *fn = clang::dyn_cast<clang::FunctionDecl>(decl);
      fn && fn->getTemplateSpecializationArgs()) {
    id += GetMangledName(fn);
  }
  if (const auto *self =
          clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
    id += GetMangledTypeName(self);
  }
  // A friend may be defined in a class that is nested in the specialization.
  if (decl->getLexicalDeclContext() != decl->getDeclContext()) {
    for (const auto *dc = decl->getLexicalDeclContext(); dc;
         dc = dc->getLexicalParent()) {
      if (const auto *spec =
              clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(dc)) {
        id += GetMangledTypeName(spec);
      }
    }
  }
  for (const auto *dc = decl->getDeclContext(); dc; dc = dc->getParent()) {
    if (const auto *spec =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(dc)) {
      id += GetMangledTypeName(spec);
    }
    if (const auto *fn = clang::dyn_cast<clang::FunctionDecl>(dc);
        fn && fn->getTemplateSpecializationArgs()) {
      id += GetMangledName(fn);
    }
  }
  return id;
}

// The mangled name of a function or type of C++ that other files may define
// too. All the definitions are of the same entity, wherever they are.
static std::optional<std::string> GetExternalName(const clang::Decl *decl) {
  auto *named = clang::dyn_cast<clang::NamedDecl>(decl);
  if (!named || !mangle_context ||
      !decl->getASTContext().getLangOpts().CPlusPlus ||
      decl->getParentFunctionOrMethod() || decl->isTemplated()) {
    return std::nullopt;
  }
  if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(function);
    if (function->isMain() || (ctor && ctor->isInheritingConstructor()) ||
        function->getReturnType()->isUndeducedType()) {
      return std::nullopt;
    }
    for (auto *context = function->getDeclContext(); context->isRecord();
         context = context->getParent()) {
      if (!clang::cast<clang::RecordDecl>(context)->getIdentifier()) {
        return std::nullopt;
      }
    }
    return function->isExternallyVisible()
               ? std::optional(GetMangledName(function))
               : std::nullopt;
  }
  auto *tag = clang::dyn_cast<clang::TagDecl>(decl);
  if (!tag || !tag->getIdentifier() || !tag->isExternallyVisible()) {
    return std::nullopt;
  }
  std::string name;
  llvm::raw_string_ostream os(name);
  mangle_context->mangleCanonicalTypeName(
      decl->getASTContext().getCanonicalTagType(tag), os);
  return name;
}

std::string GetID(const clang::Decl *decl) {
  assert(decl);
  if (auto name = GetExternalName(decl)) {
    return *std::move(name);
  }
  auto id = GetLexicalSpecializationID(decl) + GetLocationID(decl) +
            GetContextID(decl) + GetParamSignature(decl);
  // The implicit operator == is at the location of the operator <=>.
  if (auto *function = decl->getAsFunction();
      function && function->isImplicit() && IsComparisonOperator(function)) {
    id += "==";
  }
  return id;
}

std::string GetDistinctName(std::string name, const clang::NamedDecl *decl) {
  const auto *tag = clang::dyn_cast<clang::TagDecl>(decl);
  bool is_cxx = decl->getASTContext().getLangOpts().CPlusPlus;
  // In C, the names of tags are numbered already, unlike those of typedefs.
  if (!mangle_context || (!is_cxx && (!tag || tag->getIdentifier()))) {
    return name;
  }
  std::string scope;
  std::string key;
  if (!is_cxx) {
    key = GetID(tag);
  } else if (tag) {
    llvm::raw_string_ostream os(key);
    mangle_context->mangleCanonicalTypeName(
        decl->getASTContext().getCanonicalTagType(tag), os);
  } else {
    scope = GetID(clang::cast<clang::Decl>(decl->getDeclContext()));
    key = GetMangledName(decl);
  }
  // The names that are used, and the entities that each stands for.
  static std::unordered_map<std::string, std::vector<std::string>> names;
  auto &keys = names[scope + ' ' + name];
  auto it = llvm::find(keys, key);
  size_t index = it - keys.begin();
  if (it == keys.end()) {
    keys.push_back(std::move(key));
  }
  return index == 0 ? name : std::format("{}_{}", name, index + 1);
}

std::string GetMethodID(const clang::CXXMethodDecl *decl) {
  return decl->getQualifiedNameAsString() + GetID(decl);
}

clang::QualType GetTypeForDecl(clang::ASTContext &ctx,
                               const clang::NamedDecl *decl) {
  if (const auto *spec =
          llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
    llvm::ArrayRef<clang::TemplateArgument> args =
        spec->getTemplateArgs().asArray();
    llvm::SmallVector<clang::TemplateArgument, 4> canon(args.begin(),
                                                        args.end());
    ctx.canonicalizeTemplateArguments(canon);

    return ctx.getTemplateSpecializationType(
        clang::ElaboratedTypeKeyword::None,
        clang::TemplateName(spec->getSpecializedTemplate()), args, canon);
  }

  const auto *rdecl = llvm::dyn_cast<clang::TagDecl>(decl);
  assert(rdecl && "Unsupported decl type");

  return ctx.getTagType(clang::ElaboratedTypeKeyword::None,
                        rdecl->getQualifier(), rdecl, /*OwnsTag*/ false);
}

bool HasFunctionParameterPack(const clang::FunctionDecl *decl) {
  if (auto *primary = decl->getPrimaryTemplate()) {
    decl = primary->getTemplatedDecl();
  }
  return decl->getNumParams() && decl->parameters().back()->isParameterPack();
}

std::string DisambiguateAnonymousTag(const clang::TagDecl *tag) {
  if (!tag) {
    return "";
  }
  // C++ does not allow collision between tags and typedef identifiers.
  if (tag->getASTContext().getLangOpts().CPlusPlus) {
    return "";
  }
  // Tag has an identifier, nothing to disambiguate.
  if (tag->getIdentifier()) {
    return "";
  }
  // The anonymous decl is named through a typedef; guards getName() below.
  auto typedef_decl = tag->getTypedefNameForAnonDecl();
  if (!typedef_decl || !typedef_decl->getDeclName().isIdentifier()) {
    return "";
  }
  // Only disambiguate user-defined types.
  if (tag->getASTContext().getSourceManager().isInSystemHeader(
          tag->getLocation())) {
    return "";
  }
  return typedef_decl->getName().str() + '_' + tag->getKindName().str();
}

// A number that is unique to key.
static size_t GetUniqueNumber(std::string key) {
  static std::unordered_map<std::string, size_t> numbers;
  return numbers.try_emplace(std::move(key), numbers.size()).first->second;
}

static std::string GetDeclKey(const clang::NamedDecl *decl, bool internal) {
  auto key = GetMangledName(decl);
  if (internal) {
    key += GetParamSignature(decl) + GetLocationID(decl);
    if (decl->getLocation().isMacroID()) {
      // A macro may define functions with variables of the same name.
      key += GetContextID(decl);
    }
  }
  return key;
}

Symbol GetSymbol(const clang::ValueDecl *decl) {
  decl = clang::cast<clang::ValueDecl>(decl->getCanonicalDecl());
  auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
  return {
      function ? GetFunctionBaseName(function) : decl->getNameAsString(),
      GetDeclKey(decl, decl->getFormalLinkage() != clang::Linkage::External)};
}

void EscapeRustKeyword(std::string &name) {
  if (!name.empty() &&
      std::ranges::all_of(name, [](char c) { return c == '_'; })) {
    name += '_';
  }
  for (auto &keyword : rust_keywords) {
    if (!name.starts_with(keyword))
      continue;

    auto suffix = std::string_view(name).substr(strlen(keyword));
    if (std::ranges::all_of(suffix, [](char c) { return c == '_'; })) {
      name += '_';
      break;
    }
  }
}

// Whether decl is a local variable of a header of the system that is
// translated, whose name is one of those that are reserved for the translation,
// such as __n.
static bool IsLocalOfTranslatedHeader(const clang::NamedDecl *decl) {
  if (!clang::isa<clang::VarDecl, clang::BindingDecl>(decl) ||
      !decl->getDeclContext()->isFunctionOrMethod() || decl->isImplicit() ||
      !decl->getDeclName().isIdentifier() ||
      !decl->getName().starts_with("__")) {
    return false;
  }
  const auto &src_mgr = decl->getASTContext().getSourceManager();
  auto loc = src_mgr.getExpansionLoc(decl->getLocation());
  return !src_mgr.isInSystemHeader(loc) &&
         TranslatedHeaders::Contains(src_mgr.getFilename(loc));
}

std::string GetNamedDeclAsString(const clang::NamedDecl *decl) {
  auto name = decl->getDeclName().isIdentifier() ? decl->getName().str()
                                                 : decl->getNameAsString();
  if (auto *fn = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    name = GetFunctionBaseName(fn);
  }

  if (auto field = clang::dyn_cast<clang::FieldDecl>(decl)) {
    if (auto capture = AsLambdaCapture(field)) {
      return capture->capturesThis()
                 ? "this_"
                 : GetNamedDeclAsString(capture->getCapturedVar());
    }
  }

  auto *anonymous_record_var = clang::dyn_cast<clang::VarDecl>(decl);
  if (anonymous_record_var) {
    auto *record = anonymous_record_var->getType()->getAsRecordDecl();
    if (clang::isa<clang::ParmVarDecl>(decl) || !record ||
        record->getIdentifier()) {
      anonymous_record_var = nullptr;
    }
  }

  if (clang::isa<clang::DecompositionDecl>(decl)) {
    return std::format("__decomp_{}", GetUniqueNumber(GetID(decl)));
  }

  // Anonymous record or enum
  if (name.empty() &&
      (clang::isa<clang::RecordDecl>(decl) ||
       clang::isa<clang::FieldDecl>(decl) || anonymous_record_var ||
       clang::isa<clang::EnumDecl>(decl))) {
    const clang::NamedDecl *target = decl;
    if (clang::isa<clang::FieldDecl, clang::VarDecl>(decl)) {
      auto type = clang::cast<clang::ValueDecl>(decl)->getType();
      if (auto *record = type->getAsRecordDecl();
          record && !record->getIdentifier()) {
        target = record;
      }
    }
    auto *record = clang::dyn_cast<clang::CXXRecordDecl>(target);
    return std::format("{}_{}",
                       record && record->isLambda() ? "lambda" : "anon",
                       GetUniqueNumber(GetID(target)));
  }

  std::optional<size_t> id;
  auto set_id = [&](const clang::NamedDecl *decl, bool internal) {
    if (auto *symbol = FindAliasedSymbol(decl)) {
      name = symbol->name;
      id = GetUniqueNumber(symbol->key);
    } else {
      id = GetUniqueNumber(GetDeclKey(decl, internal));
    }
  };
  if (auto *fn = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    if (!clang::isa<clang::CXXMethodDecl>(fn)) {
      set_id(decl, fn->getFormalLinkage() == clang::Linkage::Internal);
    }
  } else if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
             var && IsGlobalVar(var)) {
    set_id(var->getCanonicalDecl(),
           var->getFormalLinkage() != clang::Linkage::External);
  } else if (auto *tag = clang::dyn_cast<clang::TagDecl>(decl);
             tag && (tag->getDeclContext()->isFunctionOrMethod() ||
                     tag->isInAnonymousNamespace())) {
    id = GetUniqueNumber(GetID(tag->getCanonicalDecl()));
  }
  if (id) {
    name += '_';
    name += std::to_string(*id);
  }

  if (IsLocalOfTranslatedHeader(decl)) {
    llvm::StringRef stem = name;
    stem.consume_front("__");
    name = stem.str() + (stem == "this" ? "__" : "_");
  }

  EscapeRustKeyword(name);

  if (name.empty()) {
    auto *pdecl = llvm::dyn_cast<clang::ParmVarDecl>(decl);
    if (!pdecl) {
      decl->dump();
      llvm::report_fatal_error("Unexpected unnamed construct");
    }

    if (pdecl->isExplicitObjectParameter()) {
      name = "self_";
    } else {
      name = std::format("_a{}", pdecl->getFunctionScopeIndex());
    }
  } else if (auto *pdecl = llvm::dyn_cast<clang::ParmVarDecl>(decl)) {
    // Expanded parameter packs share one name across the expansion
    if (auto *fn = llvm::dyn_cast_or_null<clang::FunctionDecl>(
            pdecl->getDeclContext());
        fn && llvm::count_if(fn->parameters(), [&](const auto *p) {
                return p->getName() == pdecl->getName();
              }) > 1) {
      name += '_';
      name += std::to_string(pdecl->getFunctionScopeIndex());
    }
  } else if (auto *var = llvm::dyn_cast<clang::VarDecl>(decl);
             var && var->isInitCapture()) {
    auto lambda =
        llvm::cast<clang::CXXMethodDecl>(var->getDeclContext())->getParent();
    if (llvm::count_if(lambda->captures(), [&](const clang::LambdaCapture &c) {
          return c.capturesVariable() &&
                 c.getCapturedVar()->getName() == var->getName();
        }) > 1) {
      auto captures = lambda->captures();
      auto it = llvm::find_if(captures, [&](const clang::LambdaCapture &c) {
        return c.capturesVariable() && c.getCapturedVar() == var;
      });
      assert(it != captures.end());
      name += '_';
      name += std::to_string(it - captures.begin());
    }
  }

  return name;
}

const char *AccessSpecifierAsString(clang::AccessSpecifier spec) {
  switch (spec) {
  case clang::AS_public:
  case clang::AS_none:
    return keyword::kPub;
  case clang::AS_protected:
  case clang::AS_private:
    return "";
  }
  std::unreachable();
}

clang::QualType GetReturnTypeOfFunction(const clang::CallExpr *expr) {
  if (auto *decl = expr->getCalleeDecl()) {
    if (auto *fn = decl->getAsFunction()) {
      return fn->getReturnType();
    }
  }

  auto callee_ty = expr->getCallee()->getType();
  if (auto *ptr_ty = callee_ty->getAs<clang::PointerType>()) {
    if (auto *fn_ty = ptr_ty->getPointeeType()->getAs<clang::FunctionType>()) {
      return fn_ty->getReturnType();
    }
  }

  assert(0 && "Unhandled function prototype");
  return {};
}

const char *GetOverloadedOperator(const clang::FunctionDecl *decl) {
  auto *method = clang::dyn_cast<clang::CXXMethodDecl>(decl);
  unsigned operands =
      decl->getNumParams() + (method && !method->isStatic() ? 1 : 0);
  switch (decl->getOverloadedOperator()) {
  case clang::OO_PlusPlus:
    return operands == 2 ? "operator_post_inc" : "operator_inc";
  case clang::OO_MinusMinus:
    return operands == 2 ? "operator_post_dec" : "operator_dec";
  case clang::OO_Minus:
    return operands == 1 ? "operator_neg" : "operator_sub";
  case clang::OO_Plus:
    return operands == 1 ? "operator_pos" : "operator_add";
  case clang::OO_Star:
    return operands == 1 ? "operator_deref" : "operator_mul";
  case clang::OO_Amp:
    return operands == 1 ? "operator_addr" : "operator_bitand";
  case clang::OO_Less:
    return "operator_lt";
  case clang::OO_Greater:
    return "operator_gt";
  case clang::OO_LessEqual:
    return "operator_le";
  case clang::OO_GreaterEqual:
    return "operator_ge";
  case clang::OO_EqualEqual:
    return "operator_eq";
  case clang::OO_ExclaimEqual:
    return "operator_ne";
  case clang::OO_Spaceship:
    return "operator_cmp";
  case clang::OO_Slash:
    return "operator_div";
  case clang::OO_Percent:
    return "operator_rem";
  case clang::OO_Caret:
    return "operator_bitxor";
  case clang::OO_Pipe:
    return "operator_bitor";
  case clang::OO_Tilde:
    return "operator_bitnot";
  case clang::OO_Exclaim:
    return "operator_not";
  case clang::OO_Equal:
    return "operator_assign";
  case clang::OO_PlusEqual:
    return "operator_add_assign";
  case clang::OO_MinusEqual:
    return "operator_sub_assign";
  case clang::OO_StarEqual:
    return "operator_mul_assign";
  case clang::OO_SlashEqual:
    return "operator_div_assign";
  case clang::OO_PercentEqual:
    return "operator_rem_assign";
  case clang::OO_CaretEqual:
    return "operator_bitxor_assign";
  case clang::OO_AmpEqual:
    return "operator_bitand_assign";
  case clang::OO_PipeEqual:
    return "operator_bitor_assign";
  case clang::OO_LessLess:
    return "operator_shl";
  case clang::OO_GreaterGreater:
    return "operator_shr";
  case clang::OO_LessLessEqual:
    return "operator_shl_assign";
  case clang::OO_GreaterGreaterEqual:
    return "operator_shr_assign";
  case clang::OO_AmpAmp:
    return "operator_and";
  case clang::OO_PipePipe:
    return "operator_or";
  case clang::OO_Comma:
    return "operator_comma";
  case clang::OO_Arrow:
    return "operator_arrow";
  case clang::OO_ArrowStar:
    return "operator_arrow_star";
  case clang::OO_Call:
    return "operator_call";
  case clang::OO_Subscript:
    return "operator_index";
  case clang::OO_New:
    return "operator_new";
  case clang::OO_Delete:
    return "operator_delete";
  case clang::OO_Array_New:
    return "operator_new_arr";
  case clang::OO_Array_Delete:
    return "operator_delete_arr";
  case clang::OO_Coawait:
    return "operator_co_await";
  default:
    assert(0 && "unsupported overloaded operator");
    return "";
  }
}

bool IsImplicitAssignmentCall(const clang::CallExpr *expr) {
  const auto *call = clang::dyn_cast<clang::CXXMemberCallExpr>(expr);
  if (!call) {
    return false;
  }
  const auto *method = call->getMethodDecl();
  if (!method || !(method->isCopyAssignmentOperator() ||
                   method->isMoveAssignmentOperator())) {
    return false;
  }
  if (method->isUserProvided() && IsUserDefinedDecl(method)) {
    return false;
  }
  return !IsConvertibleImplicitMember(method);
}

const clang::CXXRecordDecl *AsLambdaClass(clang::QualType type) {
  auto decl = type->getAsCXXRecordDecl();
  return decl && decl->isLambda() ? decl : nullptr;
}

const clang::CXXMethodDecl *
AsLambdaOperatorCall(const clang::FunctionDecl *fn) {
  auto method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(fn);
  if (!method || !method->getParent()->isLambda() ||
      method->getOverloadedOperator() != clang::OO_Call) {
    return nullptr;
  }
  return method;
}

void ForEachLambdaCallOperator(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  if (!decl->isGenericLambda()) {
    fn(decl->getLambdaCallOperator());
    return;
  }
  for (auto spec : decl->getDependentLambdaCallOperator()->specializations()) {
    if (spec->hasBody()) {
      fn(clang::cast<clang::CXXMethodDecl>(spec));
    }
  }
}

clang::CXXMethodDecl *AsLambdaCallOperator(const clang::CXXMethodDecl *method) {
  auto decl = method->getParent();
  if (!decl->isGenericLambda()) {
    return decl->getLambdaCallOperator();
  }
  auto args = method->getTemplateSpecializationArgs()->asArray();
  clang::CXXMethodDecl *found = nullptr;
  ForEachLambdaCallOperator(decl, [&](clang::CXXMethodDecl *op) {
    auto op_args = op->getTemplateSpecializationArgs()->asArray();
    if (llvm::equal(args, op_args,
                    [](const clang::TemplateArgument &a,
                       const clang::TemplateArgument &b) {
                      return a.structurallyEquals(b);
                    })) {
      found = op;
    }
  });
  if (!found) {
    llvm::report_fatal_error(
        "no call operator matches the function of the lambda");
  }
  return found;
}

unsigned
GetLambdaSpecializationIndex(const clang::FunctionDecl *call_operator) {
  std::optional<unsigned> index;
  unsigned i = 0;
  ForEachLambdaCallOperator(
      clang::cast<clang::CXXMethodDecl>(call_operator)->getParent(),
      [&](const clang::CXXMethodDecl *op) {
        if (op->getCanonicalDecl() == call_operator->getCanonicalDecl()) {
          index = i;
        }
        ++i;
      });
  assert(index);
  return *index;
}

const clang::LambdaCapture *AsLambdaCapture(const clang::FieldDecl *field) {
  auto decl = clang::dyn_cast<clang::CXXRecordDecl>(field->getParent());
  if (!decl || !decl->isLambda()) {
    return nullptr;
  }
  return decl->captures_begin() + field->getFieldIndex();
}

bool IsLambdaCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  auto decl = ctor->getParent();
  return ctor->isCopyOrMoveConstructor() && decl->isLambda();
}

bool LambdaNeedsDestruction(const clang::CXXRecordDecl *decl) {
  return llvm::any_of(decl->fields(), [](const clang::FieldDecl *field) {
    if (auto lambda = AsLambdaClass(field->getType())) {
      return LambdaNeedsDestruction(lambda);
    }
    return TypeNeedsDestruction(field->getType());
  });
}

clang::Expr *AsLambdaUncapturedConstant(const clang::FunctionDecl *fn,
                                        clang::DeclRefExpr *expr) {
  if (!AsLambdaOperatorCall(fn)) {
    return nullptr;
  }
  if (expr->isNonOdrUse() != clang::NOUR_Constant) {
    return nullptr;
  }
  auto var = clang::dyn_cast<clang::VarDecl>(expr->getDecl());
  if (!var || !var->hasLocalStorage()) {
    return nullptr;
  }
  if (var->getDeclContext() == fn) {
    return nullptr;
  }
  return var->getInit();
}

const clang::FieldDecl *AsLambdaCaptureField(const clang::FunctionDecl *fn,
                                             const clang::Expr *expr) {
  auto call = AsLambdaOperatorCall(fn);
  auto ref = clang::dyn_cast<clang::DeclRefExpr>(expr);
  if (!call || !ref || !ref->refersToEnclosingVariableOrCapture() ||
      ref->isNonOdrUse() != clang::NOUR_None) {
    return nullptr;
  }
  llvm::DenseMap<const clang::ValueDecl *, clang::FieldDecl *> fields;
  clang::FieldDecl *this_field = nullptr;
  call->getParent()->getCaptureFields(fields, this_field);
  auto field = fields.lookup(ref->getDecl());
  assert(field && "captured variable without a capture field");
  return field;
}

const clang::FieldDecl *AsLambdaCaptureThis(const clang::FunctionDecl *fn) {
  auto call = AsLambdaOperatorCall(fn);
  if (!call) {
    return nullptr;
  }
  for (auto field : call->getParent()->fields()) {
    if (AsLambdaCapture(field)->capturesThis()) {
      return field;
    }
  }
  return nullptr;
}

clang::QualType GetPassedParamType(const clang::ASTContext &ctx,
                                   clang::QualType type) {
  return UsesReturnSlot(type) ? ctx.getLValueReferenceType(type) : type;
}

clang::QualType GetConvertedVarType(const clang::ValueDecl *decl) {
  if (clang::isa<clang::ParmVarDecl>(decl)) {
    return GetPassedParamType(decl->getASTContext(), decl->getType());
  }
  return decl->getType();
}

clang::QualType GetDeclRefType(const clang::FunctionDecl *fn,
                               const clang::Expr *expr,
                               const clang::ValueDecl *decl) {
  auto field = AsLambdaCaptureField(fn, expr);
  return field ? field->getType() : GetConvertedVarType(decl);
}

bool IsUserOperatorCall(const clang::CXXOperatorCallExpr *expr) {
  const auto *callee = expr->getDirectCallee();
  if (!callee || AsLambdaOperatorCall(callee)) {
    return false;
  }
  if (callee->isDefaulted() && IsComparisonOperator(callee)) {
    const clang::Decl *owner = callee;
    // An operator <=> also declares an implicit operator ==.
    if (const auto *record = clang::dyn_cast<clang::CXXRecordDecl>(
            callee->getLexicalDeclContext())) {
      owner = record;
    } else if (const auto *method =
                   clang::dyn_cast<clang::CXXMethodDecl>(callee)) {
      owner = method->getParent();
    }
    return IsUserDefinedDecl(owner);
  }
  if (const auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee);
      method && IsConvertibleImplicitMember(method)) {
    return true;
  }
  if (!callee->isUserProvided() || !IsUserDefinedDecl(callee)) {
    return false;
  }
  if (const auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee)) {
    return !method->getParent()->isLambda();
  }
  return true;
}

std::string GetFunctionBaseName(const clang::FunctionDecl *decl) {
  if (auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(decl)) {
    auto name = "operator_" + conversion->getConversionType().getAsString();
    std::replace_if(
        name.begin(), name.end(), [](char c) { return !std::isalnum(c); }, '_');
    return name;
  }
  if (decl->isOverloadedOperator()) {
    return GetOverloadedOperator(decl);
  }
  if (auto *suffix = decl->getLiteralIdentifier()) {
    return "operator_literal_" + suffix->getName().str();
  }
  return decl->getNameAsString() + GetVersionSuffix(decl);
}

void ToIdentifier(std::string &name) {
  ReplaceAll(name, "[", "arr");
  ReplaceAll(name, "]", "arr");
  ReplaceAll(name, ";", "_");
  ReplaceAll(name, ",", "_");
  name.erase(std::remove_if(name.begin(), name.end(),
                            [](char c) {
                              return c == '<' || c == '>' || c == ' ' ||
                                     c == ':' || c == '(' || c == ')' ||
                                     c == '-';
                            }),
             name.end());
  std::replace(name.begin(), name.end(), '*', 'p');
}

bool HasMethodNamed(const clang::CXXRecordDecl *record, llvm::StringRef name) {
  return llvm::any_of(record->methods(),
                      [&](const clang::CXXMethodDecl *method) {
                        return method->getDeclName().isIdentifier() &&
                               method->getName() == name;
                      });
}

clang::CXXDestructorDecl *
GetUserDefinedDestructor(const clang::CXXRecordDecl *decl) {
  if (!decl->hasDefinition() || !IsUserDefinedDecl(decl)) {
    return nullptr;
  }
  // The destructor may be defined in another translation unit, and so may be
  // defaulted there.
  auto *dtor = decl->getDestructor();
  return dtor && dtor->isUserProvided() ? dtor : nullptr;
}

bool IsConvertedDestructor(const clang::CXXDestructorDecl *dtor) {
  auto *user = GetUserDefinedDestructor(dtor->getParent());
  return user && user->getCanonicalDecl() == dtor->getCanonicalDecl();
}

const clang::CXXMethodDecl *
GetWrappedCopyAssignment(const clang::CXXRecordDecl *decl) {
  for (auto *method : decl->methods()) {
    if (method->isCopyAssignmentOperator() && IsUserWrittenMember(method) &&
        !method->isDeleted() && !method->isVirtual() &&
        !GetRecordTrait(method) &&
        // A template that isn't instantiated isn't used.
        (method->hasBody() || !method->isTemplateInstantiation()) &&
        (!method->getParamDecl(0)->getType()->isReferenceType() ||
         !ReturnsAssignedObject(method))) {
      return method;
    }
  }
  return nullptr;
}

bool WrapsCopyAssignment(const clang::CXXRecordDecl *decl) {
  auto *method = GetWrappedCopyAssignment(decl);
  if (!method) {
    return false;
  }
  if (method->getParamDecl(0)->getType()->isReferenceType()) {
    return true;
  }
  // The parameter can only be moved to otherwise.
  return decl->needsImplicitCopyConstructor()
             ? !decl->defaultedCopyConstructorIsDeleted()
             : llvm::any_of(decl->ctors(), [](const auto *ctor) {
                 return ctor->isCopyConstructor() && !ctor->isDeleted();
               });
}

bool WrapsMoveAssignment(const clang::CXXRecordDecl *decl) {
  return GetWrappedCopyAssignment(decl) &&
         !decl->hasUserDeclaredMoveAssignment();
}

bool ImplementsRecordTrait(const clang::RecordDecl *decl,
                           const RecordTrait &trait) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return false;
  }
  if ((&trait == &kCopyAssignable && WrapsCopyAssignment(cxx)) ||
      (&trait == &kMoveAssignable && WrapsMoveAssignment(cxx))) {
    return true;
  }
  return llvm::any_of(cxx->methods(), [&](auto *method) {
    return GetRecordTrait(method) == &trait;
  });
}

bool TypeNeedsDestruction(clang::QualType type) {
  if (type->isArrayType()) {
    type = clang::QualType(type->getBaseElementTypeUnsafe(), 0);
  }
  auto *record = type->getAsCXXRecordDecl();
  if (!record || !record->hasDefinition() || record->hasTrivialDestructor()) {
    return false;
  }
  return !IsUserDefinedDecl(record) || GetUserDefinedDestructor(record) ||
         llvm::any_of(GetAllFields(record), [](const clang::FieldDecl *field) {
           return TypeNeedsDestruction(field->getType());
         });
}

std::vector<const clang::FieldDecl *>
FieldsToDestroy(const clang::CXXRecordDecl *decl) {
  std::vector<const clang::FieldDecl *> fields;
  // The active member of a union isn't known.
  if (decl->isUnion()) {
    return fields;
  }
  for (auto *field : GetAllFields(decl)) {
    if (TypeNeedsDestruction(field->getType())) {
      fields.push_back(field);
    }
  }
  std::ranges::reverse(fields);
  return fields;
}

llvm::ArrayRef<clang::ParmVarDecl *>
DefinitionParameters(const clang::FunctionDecl *decl) {
  if (auto *definition = decl->getDefinition()) {
    return definition->parameters();
  }
  return decl->parameters();
}

bool IsComparisonOperator(const clang::FunctionDecl *fn) {
  switch (fn->getOverloadedOperator()) {
  case clang::OO_EqualEqual:
  case clang::OO_ExclaimEqual:
  case clang::OO_Less:
  case clang::OO_LessEqual:
  case clang::OO_Greater:
  case clang::OO_GreaterEqual:
  case clang::OO_Spaceship:
    return true;
  default:
    return false;
  }
}

namespace {
class TranslationUnitScope {
public:
  explicit TranslationUnitScope(clang::Sema &sema)
      : sema_(sema),
        scope_(nullptr, clang::Scope::DeclScope, sema.getDiagnostics()) {
    scope_.setEntity(sema.Context.getTranslationUnitDecl());
    saved_ = std::exchange(sema.TUScope, &scope_);
  }

  ~TranslationUnitScope() { sema_.TUScope = saved_; }

  TranslationUnitScope(const TranslationUnitScope &) = delete;

  TranslationUnitScope &operator=(const TranslationUnitScope &) = delete;

  clang::Scope *get() { return &scope_; }

private:
  clang::Sema &sema_;
  clang::Scope scope_;
  clang::Scope *saved_;
};
} // namespace

bool SatisfiesStdConcept(clang::Sema &sema, llvm::StringRef name,
                         llvm::ArrayRef<clang::QualType> types) {
  auto *std_namespace = sema.getStdNamespace();
  if (!std_namespace) {
    return false;
  }
  auto &ctx = sema.getASTContext();
  clang::LookupResult lookup(sema, &ctx.Idents.get(name), {},
                             clang::Sema::LookupOrdinaryName);
  if (!sema.LookupQualifiedName(lookup, std_namespace)) {
    return false;
  }
  auto *concept_decl = lookup.getAsSingle<clang::ConceptDecl>();
  if (!concept_decl) {
    return false;
  }
  clang::TemplateArgumentListInfo args;
  for (auto type : types) {
    args.addArgument(clang::TemplateArgumentLoc(
        clang::TemplateArgument(type), ctx.getTrivialTypeSourceInfo(type)));
  }
  auto result = sema.CheckConceptTemplateId(
      {}, {}, clang::DeclarationNameInfo(concept_decl->getDeclName(), {}),
      concept_decl, concept_decl, &args);
  assert(result.isUsable());
  return clang::cast<clang::ConceptSpecializationExpr>(result.get())
      ->isSatisfied();
}

clang::Expr *BuildInheritedConstruct(clang::Sema &sema,
                                     clang::CXXConstructorDecl *ctor,
                                     clang::CXXInheritedCtorInitExpr *init) {
  TranslationUnitScope tu_scope(sema);
  auto &ctx = sema.getASTContext();
  auto loc = ctor->getLocation();
  auto *base_ctor = init->getConstructor();
  llvm::SmallVector<clang::Expr *> args;
  for (unsigned i = 0; i < ctor->getNumParams(); ++i) {
    auto *param = ctor->getParamDecl(i);
    auto type = param->getType();
    // The parameters are forwarded.
    auto kind =
        type->isLValueReferenceType() ? clang::VK_LValue : clang::VK_XValue;
    clang::Expr *arg = clang::DeclRefExpr::Create(
        ctx, clang::NestedNameSpecifierLoc(), clang::SourceLocation(), param,
        /*RefersToEnclosingVariableOrCapture=*/false, loc,
        type.getNonReferenceType(), clang::VK_LValue);
    if (UsesReturnSlot(type)) {
      // The parameter of the inherited constructor is the same object.
      args.push_back(arg);
      continue;
    }
    if (kind == clang::VK_XValue) {
      arg = clang::ImplicitCastExpr::Create(ctx, arg->getType(), clang::CK_NoOp,
                                            arg, /*BasePath=*/nullptr, kind,
                                            clang::FPOptionsOverride());
    }
    auto entity = clang::InitializedEntity::InitializeParameter(
        ctx, base_ctor->getParamDecl(i));
    auto result = sema.PerformCopyInitialization(entity, loc, arg);
    ENSURE(!result.isInvalid());
    args.push_back(result.get());
  }
  auto result = sema.BuildCXXConstructExpr(
      loc, init->getType(), base_ctor, /*Elidable=*/false, args,
      /*HadMultipleCandidates=*/false, /*IsListInitialization=*/false,
      /*IsStdInitListInitialization=*/false, /*RequiresZeroInit=*/false,
      clang::CXXConstructionKind::NonVirtualBase, clang::SourceRange());
  ENSURE(!result.isInvalid());
  return result.get();
}

namespace {
// The functions that a function uses, directly or not.
class UsedFunctions : public ProgramVisitor<UsedFunctions> {
public:
  explicit UsedFunctions(clang::FunctionDecl *function) {
    Add(function);
    while (!pending_.empty()) {
      current_ = pending_.pop_back_val();
      if (current_->isInvalidDecl()) {
        failed_.insert(current_);
      }
      TraverseDecl(current_);
      // One that couldn't be defined uses those of the bases and the fields.
      auto *method = clang::dyn_cast<clang::CXXMethodDecl>(current_);
      if (method && method->isDefaulted() && !method->hasBody()) {
        for (const auto &base : method->getParent()->bases()) {
          UseSameMember(method, base.getType());
        }
        for (const auto *field : method->getParent()->fields()) {
          UseSameMember(method, field->getType());
        }
      }
    }
  }

  // Those that have errors, or use such functions.
  const llvm::SmallPtrSet<clang::FunctionDecl *, 8> &GetFailed() {
    llvm::SmallVector<clang::FunctionDecl *> pending(failed_.begin(),
                                                     failed_.end());
    while (!pending.empty()) {
      for (auto *user : users_[pending.pop_back_val()]) {
        if (failed_.insert(user).second) {
          pending.push_back(user);
        }
      }
    }
    return failed_;
  }

  // Those whose templates are defined, which weren't instantiated.
  llvm::ArrayRef<clang::FunctionDecl *> GetMissing() const { return missing_; }

  bool shouldVisitImplicitCode() const { return true; }

  bool VisitExpr(clang::Expr *expr) {
    if (expr->containsErrors()) {
      failed_.insert(current_);
    }
    return true;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    return Use(expr->getDecl());
  }

  bool VisitMemberExpr(clang::MemberExpr *expr) {
    return Use(expr->getMemberDecl());
  }

  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    return Use(expr->getConstructor());
  }

private:
  void UseSameMember(const clang::CXXMethodDecl *method, clang::QualType type) {
    auto *record = type->getBaseElementTypeUnsafe()->getAsCXXRecordDecl();
    if (!record || !record->hasDefinition()) {
      return;
    }
    if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
      for (auto *other : record->ctors()) {
        if ((ctor->isCopyConstructor() && other->isCopyConstructor()) ||
            (ctor->isMoveConstructor() && other->isMoveConstructor())) {
          Use(other);
        }
      }
      return;
    }
    for (auto *other : record->methods()) {
      if ((method->isCopyAssignmentOperator() &&
           other->isCopyAssignmentOperator()) ||
          (method->isMoveAssignmentOperator() &&
           other->isMoveAssignmentOperator())) {
        Use(other);
      }
    }
  }

  bool Use(clang::ValueDecl *decl) {
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
        function &&
        (function->isTemplateInstantiation() || function->isDefaulted())) {
      auto *pattern = function->getTemplateInstantiationPattern();
      bool missing = pattern && pattern->isDefined() &&
                     !function->isDefined() && IsUserDefinedDecl(function);
      if (missing) {
        missing_.push_back(function);
      }
      if (missing || function->isDeleted()) {
        failed_.insert(current_);
      }
      if (auto *definition = function->getDefinition()) {
        users_[definition].push_back(current_);
        Add(definition);
      }
    }
    return true;
  }

  void Add(clang::FunctionDecl *function) {
    if (seen_.insert(function).second) {
      pending_.push_back(function);
    }
  }

  clang::FunctionDecl *current_ = nullptr;
  llvm::SmallVector<clang::FunctionDecl *> pending_;
  llvm::SmallVector<clang::FunctionDecl *> missing_;
  llvm::SmallPtrSet<clang::FunctionDecl *, 8> seen_;
  llvm::SmallPtrSet<clang::FunctionDecl *, 8> failed_;
  llvm::DenseMap<clang::FunctionDecl *,
                 llvm::SmallVector<clang::FunctionDecl *, 2>>
      users_;
};
} // namespace

// The members of a class template that can't be instantiated, as the copy
// constructor of a map whose values can't be copied, don't exist.
static void DeleteFailedInstantiations(clang::Sema &sema,
                                       clang::FunctionDecl *function) {
  // The instantiations that follow an error are skipped, though they may be
  // valid.
  llvm::SmallPtrSet<clang::FunctionDecl *, 8> tried;
  for (bool any = true; any;) {
    any = false;
    for (auto *missing : UsedFunctions(function).GetMissing()) {
      if (missing->isDefined() || !tried.insert(missing).second) {
        continue;
      }
      any = true;
      RuleDecls::Trial trial(sema);
      clang::Sema::GlobalEagerInstantiationScope instantiations(
          sema, /*Enabled=*/true, /*AtEndOfTU=*/false);
      sema.InstantiateFunctionDefinition(missing->getLocation(), missing,
                                         /*Recursive=*/true);
      instantiations.perform();
    }
  }
  for (auto *failed : UsedFunctions(function).GetFailed()) {
    failed->setBody(nullptr);
    failed->setDeletedAsWritten(true);
  }
}

void DefineImplicitMembers(clang::Sema &sema, clang::CXXRecordDecl *decl) {
  // The parameters of inherited constructors have no names.
  for (auto *ctor : decl->ctors()) {
    if (ctor->isInheritingConstructor()) {
      unsigned index = 0;
      for (auto *param : ctor->parameters()) {
        param->setDeclName(
            &sema.getASTContext().Idents.get(std::format("__a{}", index++)));
      }
    }
  }
  TranslationUnitScope tu_scope(sema);
  sema.ForceDeclarationOfImplicitMembers(decl);
  // Nothing can call a defaulted member whose requirements the template
  // arguments don't meet.
  for (auto *method : decl->methods()) {
    clang::ConstraintSatisfaction satisfaction;
    if (method->isDefaulted() && method->getTrailingRequiresClause() &&
        !method->isDependentContext() &&
        (sema.CheckFunctionConstraints(method, satisfaction) ||
         !satisfaction.IsSatisfied)) {
      method->setDeletedAsWritten(true);
    }
  }
  for (auto *field : decl->fields()) {
    if (field->hasInClassInitializer() && !field->getInClassInitializer()) {
      RuleDecls::Trial trial(sema);
      clang::Sema::GlobalEagerInstantiationScope instantiations(
          sema, /*Enabled=*/true, /*AtEndOfTU=*/false);
#if CLANG_VERSION_MAJOR >= 24
      sema.BuildCXXCtorDefaultInitExpr(decl->getLocation(), field);
#else
      sema.BuildCXXDefaultInitExpr(decl->getLocation(), field);
#endif
      instantiations.perform();
      // No constructor of the class uses an initializer that is invalid for the
      // template arguments.
      if (auto *init = field->getInClassInitializer();
          !init || init->containsErrors()) {
        field->removeInClassInitializer();
        field->setInvalidDecl(false);
      }
    }
  }
  auto define = [&](clang::FunctionDecl *fn, auto &&definer) {
    RuleDecls::Trial trial(sema);
    clang::DiagnosticErrorTrap errors(sema.getDiagnostics());
    {
      clang::Sema::GlobalEagerInstantiationScope instantiations(
          sema, /*Enabled=*/true, /*AtEndOfTU=*/false);
      definer();
      instantiations.perform();
    }
    if (trial.failed() || errors.hasErrorOccurred()) {
      DeleteFailedInstantiations(sema, fn);
      fn->setDeletedAsWritten(true);
    }
  };
  for (auto ctor : decl->ctors()) {
    // The field initializers of the default constructor are translated.
    if (ctor->isDefaultConstructor() && !ctor->doesThisDeclarationHaveABody() &&
        IsConvertibleDefaultConstructor(ctor)) {
      define(ctor, [&] {
        sema.DefineImplicitDefaultConstructor(decl->getLocation(), ctor);
      });
    }
    if (ctor->isCopyConstructor() && !ctor->isUserProvided() &&
        !ctor->doesThisDeclarationHaveABody() && !ctor->isDeleted()) {
      define(ctor, [&] {
        sema.DefineImplicitCopyConstructor(decl->getLocation(), ctor);
      });
    }
    if (ctor->isMoveConstructor() && !ctor->isUserProvided() &&
        !ctor->doesThisDeclarationHaveABody() && !ctor->isDeleted() &&
        NeedsDefaultedMoveConstructor(decl)) {
      define(ctor, [&] {
        sema.DefineImplicitMoveConstructor(decl->getLocation(), ctor);
      });
    }
  }
  for (auto *method : decl->methods()) {
    if (method->isMoveAssignmentOperator() && !method->isUserProvided() &&
        !method->doesThisDeclarationHaveABody() && !method->isDeleted() &&
        NeedsDefaultedMoveAssignment(decl)) {
      // Even if it is derived, which uses those of the bases and fields.
      define(method, [&] {
        sema.DefineImplicitMoveAssignment(decl->getLocation(), method);
      });
    }
    if (method->isCopyAssignmentOperator() && !method->isUserProvided() &&
        !method->doesThisDeclarationHaveABody() && !method->isDeleted() &&
        NeedsDefaultedCopyAssignment(decl)) {
      define(method, [&] {
        sema.DefineImplicitCopyAssignment(decl->getLocation(), method);
      });
    }
  }
  auto define_defaulted_comparison = [&](clang::FunctionDecl *fn) {
    if (!fn || !IsComparisonOperator(fn) || !fn->isDefaulted() ||
        fn->doesThisDeclarationHaveABody()) {
      return;
    }
#if CLANG_VERSION_MAJOR >= 24
    auto kind = fn->getDefaultedComparisonKind();
#else
    auto kind = sema.getDefaultedComparisonKind(fn);
#endif
    define(fn, [&] {
      sema.DefineDefaultedComparison(decl->getLocation(), fn, kind);
    });
  };
  for (auto *method : decl->methods()) {
    define_defaulted_comparison(method);
  }
  for (auto *friend_decl : decl->friends()) {
    define_defaulted_comparison(clang::dyn_cast_or_null<clang::FunctionDecl>(
        friend_decl->getFriendDecl()));
  }
}

bool IsEmittableMethod(clang::CXXMethodDecl *method) {
  if (method->isDeleted()) {
    return false;
  }
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(method)) {
    return IsConvertedDestructor(dtor) &&
           method->isThisDeclarationADefinition();
  }
  // Virtual methods go into the base trait impl
  if (IsTraitMethod(method)) {
    return false;
  }
  if (method->isPureVirtual() && !method->hasBody()) {
    return false;
  }
  if (IsComparisonOperator(method)) {
    // One that is defined after the class is translated there.
    auto *definition = method->getDefinition();
    return method->hasBody() &&
           (method->isTemplateInstantiation() || method->isOutOfLine() ||
            !definition || !definition->isOutOfLine());
  }
  if (IsConvertibleImplicitMember(method)) {
    return method->hasBody() || method->isUserProvided();
  }
  // Compiler-generated members are covered by derived traits, but
  // constructors defaulted out of line are translated from their definitions,
  // as other translation units can't know that they are defaulted.
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method);
      ctor && ctor->isInheritingConstructor()) {
    return ctor->hasBody();
  }
  if (method->isImplicit()) {
    return false;
  }
  if (auto *definition = method->getDefinition();
      definition && definition->isDefaulted() &&
      !(method->isUserProvided() &&
        clang::isa<clang::CXXConstructorDecl>(method))) {
    return false;
  }
  return method->isThisDeclarationADefinition() ||
         clang::isa<clang::CXXConstructorDecl>(method);
}

clang::QualType
GetMemberFunctionObjectType(clang::ASTContext &ctx,
                            const clang::MemberPointerType *type) {
  auto *proto = type->getPointeeType()->castAs<clang::FunctionProtoType>();
  auto object = ctx.getQualifiedType(
      ctx.getCanonicalTagType(type->getMostRecentCXXRecordDecl()),
      proto->getMethodQuals());
  return proto->getRefQualifier() == clang::RQ_RValue
             ? ctx.getRValueReferenceType(object)
             : ctx.getLValueReferenceType(object);
}

clang::QualType
GetMemberFunctionAsPointer(clang::ASTContext &ctx,
                           const clang::MemberPointerType *type) {
  auto *proto = type->getPointeeType()->castAs<clang::FunctionProtoType>();
  // The methods of volatile objects take the same receiver as others.
  auto receiver = GetMemberFunctionObjectType(ctx, type);
  if (auto object = receiver.getNonReferenceType();
      object.isVolatileQualified()) {
    object.removeLocalVolatile();
    receiver = receiver->isRValueReferenceType()
                   ? ctx.getRValueReferenceType(object)
                   : ctx.getLValueReferenceType(object);
  }
  llvm::SmallVector<clang::QualType> params = {receiver};
  llvm::append_range(params, proto->param_types());
  clang::FunctionProtoType::ExtProtoInfo info;
  info.Variadic = proto->isVariadic();
  return ctx.getPointerType(
      ctx.getFunctionType(proto->getReturnType(), params, info));
}

bool IsMemberFunctionCallee(const clang::Expr *callee) {
  auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(callee);
  return cast && cast->getCastKind() == clang::CK_ReinterpretMemberPointer;
}

bool IsFunctionPointer(clang::QualType type) {
  return type->isFunctionPointerType() || type->isMemberFunctionPointerType();
}

bool TakesReferenceReceiver(const clang::CXXMethodDecl *method) {
  return method->isImplicitObjectMemberFunction() &&
         (!IsTraitMethod(method) ||
          clang::isa<clang::CXXDestructorDecl>(method)) &&
         !method->getParent()->isLambda() &&
         !clang::isa<clang::CXXConstructorDecl>(method);
}

bool IsMethodOnPtr(const clang::CXXMethodDecl *method) {
  // Destructors are methods of a trait of their own.
  if (method->isDeleted() || method->isStatic() ||
      (IsTraitMethod(method) &&
       !clang::isa<clang::CXXDestructorDecl>(method)) ||
      clang::isa<clang::CXXConstructorDecl>(method)) {
    return false;
  }
  if (IsConvertibleImplicitMember(method)) {
    return method->hasBody();
  }
  if (method->isImplicit() && !IsComparisonOperator(method)) {
    return false;
  }
  if (!IsUserDefinedDecl(method->getParent()) ||
      method->getParent()->isLambda()) {
    return false;
  }
  // Members defaulted out of line are translated from their definitions.
  if (auto *definition = method->getDefinition();
      definition && definition->isDefaulted() && !method->isUserProvided() &&
      !IsComparisonOperator(method)) {
    return false;
  }
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(method)) {
    return !dtor->isImplicit() && !dtor->isDefaulted();
  }
  return true;
}

// `c ? a : b` -> `c ? &a : &b`
clang::ConditionalOperator *
MakeConditionalAddrOf(clang::ASTContext &ctx,
                      clang::ConditionalOperator *expr) {
  auto addr_of = [&](clang::Expr *branch) -> clang::Expr * {
    if (branch->getType()->isVoidType()) {
      // A branch that throws.
      return branch;
    }
    return clang::UnaryOperator::Create(
        ctx, branch, clang::UO_AddrOf, ctx.getPointerType(branch->getType()),
        clang::VK_PRValue, clang::OK_Ordinary, branch->getExprLoc(), false,
        clang::FPOptionsOverride());
  };
  return new (ctx) clang::ConditionalOperator(
      expr->getCond(), expr->getQuestionLoc(), addr_of(expr->getTrueExpr()),
      expr->getColonLoc(), addr_of(expr->getFalseExpr()),
      ctx.getPointerType(expr->getType()), clang::VK_PRValue,
      clang::OK_Ordinary);
}

clang::CallExpr *MakeCall(clang::ASTContext &ctx, clang::FunctionDecl *function,
                          llvm::ArrayRef<clang::Expr *> args) {
  auto *ref = clang::DeclRefExpr::Create(
      ctx, clang::NestedNameSpecifierLoc(), clang::SourceLocation(), function,
      /*RefersToEnclosingVariableOrCapture=*/false, function->getLocation(),
      function->getType(), clang::VK_LValue);
  auto *callee = clang::ImplicitCastExpr::Create(
      ctx, ctx.getPointerType(function->getType()),
      clang::CK_FunctionToPointerDecay, ref, nullptr, clang::VK_PRValue,
      clang::FPOptionsOverride());
  return clang::CallExpr::Create(ctx, callee, args, function->getReturnType(),
                                 clang::VK_PRValue, function->getLocation(),
                                 clang::FPOptionsOverride());
}

clang::Expr *MakeNew(clang::ASTContext &ctx, clang::QualType type,
                     clang::Expr *init) {
  // The evaluator of clang requires a function, if there is one.
  clang::FunctionDecl *operator_new = nullptr;
  for (auto *decl : ctx.getTranslationUnitDecl()->lookup(
           ctx.DeclarationNames.getCXXOperatorName(clang::OO_New))) {
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
        function && function->getNumParams() == 1) {
      operator_new = function;
    }
  }
  // It has no location, unlike those of the program (see UsesOwnAllocation).
  clang::SourceRange range;
  return clang::CXXNewExpr::Create(
      ctx, /*IsGlobalNew=*/false, operator_new, /*OperatorDelete=*/nullptr,
      clang::ImplicitAllocationParameters(clang::AlignedAllocationMode::No),
      /*UsualArrayDeleteWantsSize=*/false, /*PlacementArgs=*/{},
      /*TypeIdParens=*/clang::SourceRange(), /*ArraySize=*/std::nullopt,
      init ? clang::CXXNewInitializationStyle::Parens
           : clang::CXXNewInitializationStyle::None,
      init, ctx.getPointerType(type), ctx.getTrivialTypeSourceInfo(type), range,
      range);
}

bool IsMutableLvalueReference(clang::QualType type) {
  return type->isLValueReferenceType() &&
         !type->getPointeeType().isConstQualified();
}

clang::Expr *MakeDeref(clang::ASTContext &ctx, clang::Expr *ptr) {
  return clang::UnaryOperator::Create(
      ctx, ptr, clang::UO_Deref, ptr->getType()->getPointeeType(),
      clang::VK_LValue, clang::OK_Ordinary, ptr->getExprLoc(), false,
      clang::FPOptionsOverride());
}

clang::Expr *ToAddrOf(clang::ASTContext &ctx, clang::Expr *expr) {
  return clang::UnaryOperator::Create(
      ctx, expr, clang::UnaryOperatorKind::UO_AddrOf, expr->getType(),
      expr->getValueKind(), expr->getObjectKind(), expr->getExprLoc(), false,
      {});
}

clang::CXXConstructExpr *MakeConstructExpr(clang::ASTContext &ctx,
                                           clang::QualType type,
                                           clang::CXXConstructorDecl *ctor,
                                           llvm::ArrayRef<clang::Expr *> args) {
  return clang::CXXConstructExpr::Create(
      ctx, type, clang::SourceLocation(), ctor,
      /*Elidable=*/false, args,
      /*HadMultipleCandidates=*/false,
      /*ListInitialization=*/false,
      /*StdInitListInitialization=*/false,
      /*ZeroInitialization=*/false, clang::CXXConstructionKind::Complete,
      clang::SourceRange());
}

clang::CXXConstructExpr *
MakeDefaultConstructExpr(clang::ASTContext &ctx,
                         const clang::CXXRecordDecl *decl,
                         clang::CXXConstructorDecl *ctor) {
  std::vector<clang::Expr *> args;
  for (auto *param : ctor->parameters()) {
    args.push_back(clang::CXXDefaultArgExpr::Create(ctx, param->getLocation(),
                                                    param, nullptr, ctor));
  }
  return MakeConstructExpr(ctx, ctx.getCanonicalTagType(decl), ctor, args);
}

bool IsPlacementNew(const clang::CXXNewExpr *expr) {
  auto *operator_new = expr->getOperatorNew();
  return operator_new && operator_new->isReservedGlobalPlacementOperator();
}

clang::Expr *GetNewInitializer(clang::ASTContext &ctx,
                               clang::CXXNewExpr *expr) {
  auto *init = expr->getInitializer();
  if (!init || !expr->isArray()) {
    return init;
  }
  auto loc = init->getBeginLoc();
  auto make_list = [&](clang::QualType type,
                       llvm::ArrayRef<clang::Expr *> inits) {
    auto *list = new (ctx) clang::InitListExpr(ctx, loc, inits, loc, true);
    list->setType(type);
    return list;
  };
  if (auto *paren = clang::dyn_cast<clang::CXXParenListInitExpr>(init)) {
    auto *list = make_list(paren->getType(), paren->getInitExprs());
    if (auto *filler = paren->getArrayFiller()) {
      list->setArrayFiller(filler);
    }
    return list;
  }
  auto *first = init;
  if (auto *list = clang::dyn_cast<clang::InitListExpr>(init);
      list && list->getNumInits() == 1) {
    first = list->getInit(0);
  }
  auto *string = clang::dyn_cast<clang::StringLiteral>(first->IgnoreParens());
  auto element = expr->getAllocatedType().getUnqualifiedType();
  if (!string || !element->isAnyCharacterType()) {
    return init;
  }
  std::vector<clang::Expr *> units;
  for (unsigned i = 0; i < string->getLength(); ++i) {
    auto *unit = clang::IntegerLiteral::Create(
        ctx, llvm::APInt(ctx.getIntWidth(ctx.IntTy), string->getCodeUnit(i)),
        ctx.IntTy, loc);
    units.push_back(clang::ImplicitCastExpr::Create(
        ctx, element, clang::CK_IntegralCast, unit, nullptr, clang::VK_PRValue,
        clang::FPOptionsOverride()));
  }
  auto length = expr->getArraySize();
  auto constant =
      length && *length ? (*length)->getIntegerConstantExpr(ctx) : std::nullopt;
  auto size = constant ? constant->getZExtValue() : units.size() + 1;
  auto *list = make_list(
      ctx.getConstantArrayType(element, llvm::APInt(64, size), nullptr,
                               clang::ArraySizeModifier::Normal, 0),
      units);
  list->setArrayFiller(new (ctx) clang::ImplicitValueInitExpr(element));
  return list;
}

clang::CXXConstructExpr *GetArrayNewElementConstruct(clang::ASTContext &ctx,
                                                     clang::CXXNewExpr *expr) {
  auto *record = expr->getAllocatedType()->getAsCXXRecordDecl();
  auto *construct =
      clang::dyn_cast_or_null<clang::CXXConstructExpr>(expr->getInitializer());
  if (!record || !construct || construct->getConstructor()->isTrivial()) {
    return nullptr;
  }
  auto *element =
      MakeDefaultConstructExpr(ctx, record, construct->getConstructor());
  return BuildsInStorage(element) ? element : nullptr;
}

std::optional<clang::ArrayRef<clang::TemplateArgument>>
GetTemplateArgs(clang::QualType qual_type, clang::Expr *expr) {
  if (auto ty = clang::dyn_cast<clang::TemplateSpecializationType>(qual_type)) {
    return ty->template_arguments();
  }

  if (auto *decl = qual_type->getAsCXXRecordDecl()) {
    if (auto *tpldecl =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
      return tpldecl->getTemplateArgs().asArray();
    }
  }

  if (!expr) {
    return std::nullopt;
  }

  if (auto *call = clang::dyn_cast<clang::CallExpr>(expr)) {
    expr = call->getCallee();
  }
  expr = expr->IgnoreCasts();

  switch (expr->getStmtClass()) {
  case clang::Stmt::MemberExprClass: {
    if (auto *member = clang::dyn_cast<clang::MemberExpr>(expr)) {
      if (auto *method =
              clang::dyn_cast<clang::CXXMethodDecl>(member->getMemberDecl())) {
        qual_type = method->getThisType();
      }
    }
    break;
  }
  case clang::Stmt::DeclRefExprClass: {
    if (auto *value_decl =
            clang::dyn_cast<clang::DeclRefExpr>(expr)->getDecl()) {
      if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(value_decl);
          method && method->isOverloadedOperator()) {
        qual_type = method->getThisType();
        break;
      } else if (auto *function = value_decl->getAsFunction()) {
        qual_type = function->getReturnType();
        break;
      }
    }
    break;
  }
  default:
    qual_type = expr->getType()->getCanonicalTypeInternal();
    break;
  }

  if (auto pt = qual_type->getPointeeType(); !pt.isNull())
    qual_type = pt;

  return GetTemplateArgs(qual_type);
}

clang::Expr *GetCallObject(clang::CallExpr *expr) {
  if (auto *member = clang::dyn_cast<clang::MemberExpr>(
          expr->getCallee()->IgnoreParenImpCasts())) {
    return member->getBase();
  }
  if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (opcall->getNumArgs() > 0)
      return opcall->getArg(0)->IgnoreParenImpCasts();
  }
  return nullptr;
}

static void GetAllVarsImpl(const clang::Stmt *stmt,
                           std::unordered_set<const clang::ValueDecl *> &vars) {
  if (!stmt) {
    return;
  }

  if (auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    if (!clang::isa<clang::EnumConstantDecl>(decl_ref->getDecl())) {
      vars.insert(decl_ref->getDecl());
    }
  } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(stmt)) {
    vars.insert(member->getMemberDecl());
    GetAllVarsImpl(member->getBase(), vars);
  }

  for (auto *child : stmt->children()) {
    GetAllVarsImpl(child, vars);
  }
}

std::unordered_set<const clang::ValueDecl *>
GetAllVars(const clang::Stmt *stmt) {
  std::unordered_set<const clang::ValueDecl *> vars;
  GetAllVarsImpl(stmt, vars);
  return vars;
}

// Whether pred holds for stmt or for any statement in it.
static bool AnyStmt(const clang::Stmt *stmt,
                    llvm::function_ref<bool(const clang::Stmt *)> pred) {
  return stmt &&
         (pred(stmt) ||
          std::ranges::any_of(stmt->children(), [&](const clang::Stmt *child) {
            return AnyStmt(child, pred);
          }));
}

bool IsAllocaCall(const clang::Stmt *stmt) {
  auto *call = clang::dyn_cast<clang::CallExpr>(stmt);
  auto *callee = call ? call->getDirectCallee() : nullptr;
  if (!callee || !callee->getBuiltinID()) {
    return false;
  }
  auto name = callee->getName();
  return name == "alloca" || name.starts_with("__builtin_alloca");
}

bool CallsAlloca(const clang::Stmt *stmt) {
  return AnyStmt(stmt, IsAllocaCall);
}

namespace {
class FunctionStateFinder
    : public clang::RecursiveASTVisitor<FunctionStateFinder> {
public:
  bool Found() const { return found_; }

  bool VisitVarDecl(clang::VarDecl *decl) {
    declared_.insert(decl);
    return true;
  }

  bool VisitCXXThisExpr(clang::CXXThisExpr *) {
    found_ = true;
    return false;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    auto *decl = expr->getDecl();
    if (auto *var = clang::dyn_cast<clang::VarDecl>(decl)) {
      found_ |= var->hasLocalStorage() && !declared_.contains(var);
    } else if (clang::isa<clang::BindingDecl>(decl)) {
      found_ |= decl->getDeclContext()->isFunctionOrMethod();
    }
    return !found_;
  }

private:
  std::unordered_set<const clang::VarDecl *> declared_;
  bool found_ = false;
};
} // namespace

bool UsesFunctionState(const clang::Expr *expr) {
  FunctionStateFinder finder;
  finder.TraverseStmt(const_cast<clang::Expr *>(expr));
  return finder.Found();
}

bool ReferencesVar(const clang::Stmt *stmt, const clang::VarDecl *var) {
  if (!stmt || clang::isa<clang::UnaryExprOrTypeTraitExpr>(stmt)) {
    return false;
  }
  if (auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    return decl_ref->getDecl() == var;
  }
  return std::ranges::any_of(stmt->children(), [var](const clang::Stmt *child) {
    return ReferencesVar(child, var);
  });
}

void GlobalDependencies::Dependencies::Add(const clang::Stmt *stmt) {
  if (!stmt || clang::isa<clang::UnaryExprOrTypeTraitExpr>(stmt)) {
    return;
  }
  if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    AddDecl(ref->getDecl());
  } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(stmt)) {
    AddDecl(member->getMemberDecl());
  } else if (auto *ctor = clang::dyn_cast<clang::CXXConstructExpr>(stmt)) {
    AddDecl(ctor->getConstructor());
  } else if (auto *arg = clang::dyn_cast<clang::CXXDefaultArgExpr>(stmt)) {
    Add(arg->getExpr());
  } else if (auto *init = clang::dyn_cast<clang::CXXDefaultInitExpr>(stmt)) {
    Add(init->getExpr());
  }
  for (const auto *child : stmt->children()) {
    Add(child);
  }
}

void GlobalDependencies::Dependencies::AddDecl(const clang::ValueDecl *decl) {
  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && IsGlobalVar(var)) {
    globals.push_back(var);
  } else if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    functions.push_back(function);
  }
}

const GlobalDependencies::Dependencies &
GlobalDependencies::GetDependencies(const clang::FunctionDecl *function) {
  auto [it, inserted] = functions_.try_emplace(function);
  if (inserted) {
    it->second.Add(function->getBody());
    if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(function)) {
      for (auto *init : ctor->inits()) {
        it->second.Add(init->getInit());
      }
    }
  }
  return it->second;
}

void GlobalDependencies::ForEach(
    const clang::Stmt *stmt, bool in_functions,
    llvm::function_ref<void(const clang::VarDecl *)> f) {
  Dependencies own;
  own.Add(stmt);
  llvm::for_each(own.globals, f);
  if (!in_functions) {
    return;
  }
  llvm::DenseSet<const clang::FunctionDecl *> seen;
  auto pending = std::move(own.functions);
  while (!pending.empty()) {
    const clang::FunctionDecl *function = pending.back()->getDefinition();
    pending.pop_back();
    if (!function || !IsUserDefinedDecl(function) ||
        IsInLibraryHeader(function) || !seen.insert(function).second) {
      continue;
    }
    const auto &dependencies = GetDependencies(function);
    llvm::for_each(dependencies.globals, f);
    llvm::append_range(pending, dependencies.functions);
  }
}

// Whether stmt refers to var other than to take its address.
static bool ReadsVar(const clang::Stmt *stmt, const clang::VarDecl *var) {
  if (!stmt) {
    return false;
  }
  if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    return ref->getDecl() == var;
  }
  if (auto *unary = clang::dyn_cast<clang::UnaryOperator>(stmt);
      unary && unary->getOpcode() == clang::UO_AddrOf) {
    return false;
  }
  return llvm::any_of(stmt->children(), [&](const clang::Stmt *child) {
    return ReadsVar(child, var);
  });
}

const clang::InitListExpr *GetSelfReadingList(const clang::Expr *init,
                                              const clang::VarDecl *var) {
  auto *list = clang::dyn_cast_or_null<clang::InitListExpr>(
      init ? init->IgnoreParenImpCasts() : nullptr);
  if (!list || list->isTransparent() || !ReadsVar(list, var)) {
    return nullptr;
  }
  if (list->getType()->isConstantArrayType()) {
    return list;
  }
  auto *record = list->getType()->getAsRecordDecl();
  auto *cxx_record = clang::dyn_cast_or_null<clang::CXXRecordDecl>(record);
  return record && !record->isUnion() &&
                 (!cxx_record || cxx_record->getNumBases() == 0)
             ? list
             : nullptr;
}

namespace {
// The variable, or nullptr for this, that an lvalue is reached through, and the
// fields that lead from it to the lvalue, where nullptr is an element or what a
// pointer points to.
struct ObjectPath {
  const clang::ValueDecl *root = nullptr;
  std::vector<const clang::ValueDecl *> steps;
};

std::optional<ObjectPath> GetObjectPath(const clang::ASTContext &ctx,
                                        const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  if (clang::isa<clang::CXXThisExpr>(expr)) {
    return ObjectPath{};
  }
  if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr)) {
    return ObjectPath{.root = ref->getDecl()};
  }
  const clang::Expr *base = nullptr;
  const clang::ValueDecl *step = nullptr;
  if (auto *member = clang::dyn_cast<clang::MemberExpr>(expr)) {
    base = member->getBase();
    step = clang::dyn_cast<clang::FieldDecl>(member->getMemberDecl());
    if (!step) {
      return std::nullopt;
    }
  } else if (auto *elem = clang::dyn_cast<clang::ArraySubscriptExpr>(expr)) {
    base = elem->getBase();
  } else if (auto *op = clang::dyn_cast<clang::UnaryOperator>(expr);
             op && op->getOpcode() == clang::UO_Deref) {
    base = op->getSubExpr();
  } else if (auto *call = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
             call && (call->getOperator() == clang::OO_Subscript ||
                      call->getOperator() == clang::OO_Star ||
                      call->getOperator() == clang::OO_Arrow)) {
    base = call->getArg(0);
  } else if (auto *at = clang::dyn_cast<clang::CXXMemberCallExpr>(expr);
             at && at->isLValue() && !IsUserDefinedDecl(at->getMethodDecl())) {
    // An element of a container, e.g., at(i) or back().
    base = at->getImplicitObjectArgument();
  } else {
    return std::nullopt;
  }
  // The other operands are indices.
  if (llvm::any_of(expr->children(), [&](const clang::Stmt *child) {
        auto *index = clang::dyn_cast_or_null<clang::Expr>(child);
        return index &&
               index->IgnoreParenImpCasts() != base->IgnoreParenImpCasts() &&
               !clang::isa<clang::MemberExpr>(index) &&
               index->HasSideEffects(ctx);
      })) {
    return std::nullopt;
  }
  auto path = GetObjectPath(ctx, base);
  if (path) {
    path->steps.push_back(step);
  }
  return path;
}
} // namespace

bool IsPlaceInObject(const clang::ASTContext &ctx, const clang::Expr *expr) {
  return GetObjectPath(ctx, expr).has_value();
}

bool MayOverlapInObject(const clang::ASTContext &ctx, const clang::Expr *a,
                        const clang::Expr *b) {
  auto x = GetObjectPath(ctx, a);
  auto y = GetObjectPath(ctx, b);
  if (!x || !y || x->root != y->root) {
    return false;
  }
  for (auto [p, q] : llvm::zip(x->steps, y->steps)) {
    if (p && q && p != q) {
      return false;
    }
  }
  return true;
}

bool ReferToCommonVar(const clang::Stmt *a, const clang::Stmt *b) {
  auto a_vars = GetAllVars(a);
  return std::ranges::any_of(GetAllVars(b), [&](const clang::ValueDecl *var) {
    return a_vars.contains(var);
  });
}

static bool IsPointerVar(const clang::ValueDecl *var) {
  return var->getType()->isPointerType() || var->getType()->isReferenceType();
}

bool RefersToPointer(const clang::Stmt *stmt) {
  return std::ranges::any_of(GetAllVars(stmt), IsPointerVar);
}

bool IsTriviallyDefaultConstructible(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return !cxx || cxx->hasTrivialDefaultConstructor();
}

std::optional<std::pair<clang::QualType, uint64_t>>
GetStdArray(clang::QualType type) {
  auto *spec = clang::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
      type->getAsCXXRecordDecl());
  if (!spec || !spec->isInStdNamespace() || spec->getName() != "array") {
    return std::nullopt;
  }
  auto &args = spec->getTemplateArgs();
  return std::pair(args[0].getAsType(), args[1].getAsIntegral().getZExtValue());
}

bool IsPlainData(clang::QualType type) {
  type = type.getCanonicalType();
  while (auto *array = type->getAsArrayTypeUnsafe()) {
    type = array->getElementType().getCanonicalType();
  }
  if (!type->isRecordType()) {
    return type->isScalarType();
  }
  auto *decl = type->getAsRecordDecl()->getDefinition();
  if (!decl || !IsUserDefinedDecl(decl) || decl->isLambda()) {
    return false;
  }
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
    if (!cxx->hasTrivialDestructor() || cxx->isDynamicClass() ||
        !llvm::all_of(cxx->bases(), [](const clang::CXXBaseSpecifier &base) {
          return IsPlainData(base.getType());
        })) {
      return false;
    }
  }
  return llvm::all_of(decl->fields(), [](const clang::FieldDecl *field) {
    return IsPlainData(field->getType());
  });
}

// The list that initializes the anonymous struct or union that is the member at
// depth - 1 of the chain of members of each initializer, or null without any.
static clang::Expr *GetAnonymousMemberInitializer(
    clang::ASTContext &ctx, const clang::FieldDecl *anonymous,
    llvm::ArrayRef<const clang::CXXCtorInitializer *> inits, unsigned depth) {
  if (inits.empty()) {
    return nullptr;
  }
  auto *record = anonymous->getType()->getAsRecordDecl();
  clang::FieldDecl *initialized = nullptr;
  llvm::SmallVector<clang::Expr *> values;
  for (auto *field : record->fields()) {
    llvm::SmallVector<const clang::CXXCtorInitializer *> own;
    clang::Expr *value = nullptr;
    for (const auto *init : inits) {
      auto chain = init->getIndirectMember()->chain();
      if (chain[depth] != field) {
        continue;
      }
      if (chain.size() == depth + 1) {
        value = init->getInit();
      } else {
        own.push_back(init);
      }
    }
    if (!value) {
      value = GetAnonymousMemberInitializer(ctx, field, own, depth + 1);
    }
    if (value) {
      initialized = field;
    } else if (record->isUnion()) {
      continue;
    } else {
      value = new (ctx) clang::ImplicitValueInitExpr(field->getType());
    }
    values.push_back(value);
  }
  auto loc = inits.front()->getSourceLocation();
  auto *list = new (ctx)
      clang::InitListExpr(ctx, loc, values, loc, /*isExplicit=*/false);
  list->setType(anonymous->getType());
  if (record->isUnion()) {
    list->setInitializedFieldInUnion(initialized);
  }
  return list;
}

clang::Expr *GetFieldInitializer(const clang::CXXConstructorDecl *ctor,
                                 const clang::FieldDecl *field) {
  if (auto *base = GetBaseOfField(field)) {
    for (const auto *init : ctor->inits()) {
      if (init->isBaseInitializer() &&
          init->isBaseVirtual() == base->isVirtual() &&
          field->getASTContext().hasSameUnqualifiedType(
              clang::QualType(init->getBaseClass(), 0), field->getType())) {
        return init->getInit();
      }
    }
    return nullptr;
  }
  llvm::SmallVector<const clang::CXXCtorInitializer *> indirect;
  for (const auto *init : ctor->inits()) {
    if (init->isMemberInitializer() && init->getMember() == field) {
      return init->getInit();
    }
    if (init->isIndirectMemberInitializer() &&
        init->getIndirectMember()->chain().front() == field) {
      indirect.push_back(init);
    }
  }
  if (auto *list = GetAnonymousMemberInitializer(field->getASTContext(), field,
                                                 indirect, 1)) {
    return list;
  }
  return field->getInClassInitializer();
}

static bool IsValueDefaultFieldInit(const clang::FieldDecl *field,
                                    const clang::Expr *init) {
  if (auto *default_init = clang::dyn_cast_or_null<clang::CXXDefaultInitExpr>(
          init ? init->IgnoreImplicit() : nullptr)) {
    init = default_init->getExpr();
  }
  if (init && ReferencesThis(init)) {
    return false;
  }
  auto *record =
      field->getType()->getBaseElementTypeUnsafe()->getAsRecordDecl();
  if (!record) {
    return true;
  }
  if (!IsUserDefinedDecl(record) || !HasValueDefaultConstructor(record)) {
    return false;
  }
  if (!init) {
    return true;
  }
  init = init->IgnoreImplicit();
  if (auto *construct = clang::dyn_cast<clang::CXXConstructExpr>(init)) {
    return construct->getConstructor()->isDefaultConstructor() &&
           construct->getNumArgs() == 0;
  }
  if (auto *list = clang::dyn_cast<clang::InitListExpr>(init)) {
    return list->getNumInits() == 0;
  }
  return clang::isa<clang::ImplicitValueInitExpr>(init);
}

bool ConstructsDefaultValue(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  if (!ctor->isDefaultConstructor() || !IsUserDefinedDecl(parent)) {
    return false;
  }
  auto *default_ctor = GetConvertedDefaultConstructor(parent);
  return default_ctor &&
         default_ctor->getCanonicalDecl() == ctor->getCanonicalDecl() &&
         HasValueDefaultConstructor(parent);
}

bool HasValueDefaultConstructor(const clang::RecordDecl *decl) {
  if (IsTriviallyDefaultConstructible(decl)) {
    return true;
  }
  auto *cxx = clang::cast<clang::CXXRecordDecl>(decl);
  // The implicit constructor may be deleted, but the constructors of the class
  // that has an anonymous union start with a union that has no active member.
  if (cxx->isUnion() && !cxx->hasUserProvidedDefaultConstructor()) {
    return true;
  }
  auto *ctor = GetConvertedDefaultConstructor(cxx);
  if (!ctor || ctor->getNumParams() != 0 || cxx->isPolymorphic() ||
      cxx->getNumVBases() != 0 ||
      cxx->getNumBases() != GetBaseFields(cxx).size()) {
    return false;
  }
  auto *definition =
      clang::dyn_cast_or_null<clang::CXXConstructorDecl>(ctor->getDefinition());
  // Every translation unit that sees the record must make the same choice, so
  // the definition must be in the file that defines the record.
  auto &src_mgr = cxx->getASTContext().getSourceManager();
  if (!definition ||
      src_mgr.getFileID(src_mgr.getExpansionLoc(definition->getLocation())) !=
          src_mgr.getFileID(src_mgr.getExpansionLoc(cxx->getLocation()))) {
    return false;
  }
  if (auto *body = definition->getBody()) {
    auto *compound = clang::dyn_cast<clang::CompoundStmt>(body);
    if (!compound || !compound->body_empty()) {
      return false;
    }
  }
  UnwindFinder finder(cxx->getASTContext());
  for (auto *field : GetAllFields(cxx)) {
    auto *init = GetFieldInitializer(definition, field);
    if (!IsValueDefaultFieldInit(field, init)) {
      return false;
    }
    finder.Add(field->getType(), init);
  }
  return !finder.Unwinds();
}

bool DefaultInitHasSideEffects(const clang::ASTContext &ctx,
                               clang::QualType type) {
  auto *record = ctx.getBaseElementType(type)->getAsCXXRecordDecl();
  if (!record || record->hasTrivialDefaultConstructor()) {
    return false;
  }
  if (!record->hasDefaultConstructor() ||
      record->hasUserProvidedDefaultConstructor()) {
    return true;
  }
  for (const auto &base : record->bases()) {
    if (DefaultInitHasSideEffects(ctx, base.getType())) {
      return true;
    }
  }
  for (auto *field : record->fields()) {
    if (auto *init = field->getInClassInitializer()) {
      if (init->HasSideEffects(ctx)) {
        return true;
      }
    } else if (DefaultInitHasSideEffects(ctx, field->getType())) {
      return true;
    }
  }
  return false;
}

bool ReadsMemory(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(s);
    return cast && cast->getCastKind() == clang::CK_LValueToRValue;
  });
}

bool CreatesTemporary(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    return clang::isa<clang::MaterializeTemporaryExpr>(s);
  });
}

bool ReferencesThis(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    return clang::isa<clang::CXXThisExpr>(s);
  });
}

std::vector<clang::Expr *>
BuildUnifiedArgs(clang::Expr *expr, clang::Expr **args, unsigned num_args) {
  std::vector<clang::Expr *> all_args;
  if (auto *mcall = clang::dyn_cast<clang::CXXMemberCallExpr>(expr)) {
    all_args.push_back(mcall->getImplicitObjectArgument());
  } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(expr)) {
    auto *base = RuleDecls::GetMacroMemberBase(
        member->getMemberDecl()->getASTContext().getSourceManager(), member);
    all_args.push_back(
        const_cast<clang::Expr *>(base ? base : member->getBase()));
  }
  for (unsigned i = 0; i < num_args; ++i) {
    all_args.push_back(args[i]);
  }
  return all_args;
}

clang::Expr *BuildInitExpr(clang::Sema &sema, clang::QualType type,
                           llvm::ArrayRef<clang::Expr *> args,
                           clang::SourceLocation loc) {
  llvm::SmallVector<clang::Expr *, 4> init_args(args.begin(), args.end());
  auto kind = args.size() == 1 && clang::isa<clang::InitListExpr>(
                                      args[0]->IgnoreParenImpCasts())
                  ? clang::InitializationKind::CreateDirectList(loc)
                  : clang::InitializationKind::CreateDirect(loc, {}, {});
  auto entity = clang::InitializedEntity::InitializeTemporary(type);
  clang::InitializationSequence seq(sema, entity, kind, init_args);
  if (!seq) {
    return nullptr;
  }

  auto result = seq.Perform(sema, entity, kind, init_args);
  if (result.isInvalid()) {
    return nullptr;
  }

  return result.get();
}

bool EvaluateTypeTrait(clang::Sema &sema, clang::TypeTrait kind,
                       llvm::ArrayRef<clang::QualType> types) {
  auto &ctx = sema.getASTContext();
  llvm::SmallVector<clang::TypeSourceInfo *, 2> args;
  for (auto type : types) {
    args.push_back(ctx.getTrivialTypeSourceInfo(type));
  }
  auto result = sema.BuildTypeTrait(kind, {}, args, {});
  assert(result.isUsable());
  return clang::cast<clang::TypeTraitExpr>(result.get())->getBoolValue();
}

// The object that is called, as the lambda that it is derived from if that has
// an explicit object parameter, which takes the whole object.
static clang::Expr *GetCalledLambda(clang::CXXOperatorCallExpr *expr) {
  auto *object = expr->getArg(0);
  auto *method =
      clang::dyn_cast_or_null<clang::CXXMethodDecl>(expr->getDirectCallee());
  auto *record = object->getType()->getAsCXXRecordDecl();
  if (!method || !method->isExplicitObjectMemberFunction() || !record ||
      !method->getParent()->isLambda()) {
    return object;
  }
  auto &ctx = method->getASTContext();
  clang::CXXBasePaths paths;
  if (!record->isDerivedFrom(method->getParent(), paths)) {
    // The lambda may be converted to the type of the parameter.
    auto is_lambda = [&](const clang::Expr *expr) {
      return declaresSameEntity(expr->getType()->getAsCXXRecordDecl(),
                                method->getParent());
    };
    for (clang::Expr *source = object; !is_lambda(object);) {
      source = source->IgnoreImplicit();
      if (is_lambda(source)) {
        return source;
      }
      if (auto *construct = clang::dyn_cast<clang::CXXConstructExpr>(source);
          construct && construct->getNumArgs() != 0) {
        source = construct->getArg(0);
      } else if (auto *call =
                     clang::dyn_cast<clang::CXXMemberCallExpr>(source)) {
        source = call->getImplicitObjectArgument();
      } else {
        break;
      }
    }
    return object;
  }
  clang::CXXCastPath path;
  for (const auto &element : paths.front()) {
    path.push_back(const_cast<clang::CXXBaseSpecifier *>(element.Base));
  }
  return clang::ImplicitCastExpr::Create(
      ctx,
      ctx.getQualifiedType(ctx.getCanonicalTagType(method->getParent()),
                           object->getType().getQualifiers()),
      clang::CK_UncheckedDerivedToBase, object, &path, object->getValueKind(),
      clang::FPOptionsOverride());
}

clang::Expr *GetCallee(clang::CallExpr *expr) {
  if (auto op_call = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (op_call->getOperator() == clang::OO_Call) {
      return GetCalledLambda(op_call);
    }
  }
  if (auto member_call = clang::dyn_cast<clang::CXXMemberCallExpr>(expr);
      member_call && AsLambdaOperatorCall(member_call->getMethodDecl())) {
    return member_call->getImplicitObjectArgument();
  }
  return expr->getCallee();
}

bool HasReceiver(clang::Expr *expr) {
  if (clang::isa<clang::CXXMemberCallExpr, clang::MemberExpr>(expr))
    return true;
  if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (auto *callee = opcall->getCalleeDecl()) {
      return clang::isa<clang::CXXMethodDecl>(callee);
    }
  }
  return false;
}

std::optional<clang::QualType> GetParamType(clang::Expr *expr,
                                            unsigned arg_idx) {
  const clang::FunctionDecl *fn = nullptr;
  if (auto *call = clang::dyn_cast<clang::CallExpr>(expr)) {
    fn = call->getDirectCallee();
  } else if (auto *ctor = clang::dyn_cast<clang::CXXConstructExpr>(expr)) {
    fn = ctor->getConstructor();
  }
  if (!fn) {
    return std::nullopt;
  }
  unsigned param_idx = arg_idx - HasReceiver(expr);
  if (param_idx >= fn->getNumParams()) {
    return std::nullopt;
  }
  return fn->getParamDecl(param_idx)->getType();
}

bool IsUserCall(clang::ASTContext &ctx, const clang::Expr *expr) {
  if (auto *construct =
          clang::dyn_cast_or_null<clang::CXXConstructExpr>(expr)) {
    return IsUserDefinedDecl(construct->getConstructor()->getParent());
  }
  auto *call = clang::dyn_cast_or_null<clang::CallExpr>(expr);
  return call && !Mapper::Contains(ctx, call);
}

bool CallCanReturnArg(clang::ASTContext &ctx, clang::Expr *expr,
                      unsigned arg_idx) {
  if (clang::isa<clang::CXXConstructExpr>(expr)) {
    return false;
  }
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  auto *fn = call ? call->getDirectCallee() : nullptr;
  if (!fn) {
    return true;
  }
  auto result = fn->getReturnType();
  if (result->isPointerType()) {
    return true;
  }
  if (!result->isReferenceType()) {
    return false;
  }
  auto param = GetParamType(expr, arg_idx);
  return !param || ctx.hasSameType(*param, result);
}

std::optional<clang::QualType> GetParamImplicitConvertTarget(clang::Expr *expr,
                                                             unsigned arg_idx) {
  auto type = GetParamType(expr, arg_idx);
  if (!type) {
    return std::nullopt;
  }
  return type->getNonReferenceType();
}

bool IsAliasOfInit(clang::ASTContext &ctx, const clang::VarDecl *var) {
  auto *init = var->getInit();
  // The temporary lives as long as the variable, and is made only once.
  if (auto *full = clang::dyn_cast_or_null<clang::FullExpr>(init)) {
    init = full->getSubExpr();
  }
  if (init &&
      clang::isa<clang::MaterializeTemporaryExpr>(init->IgnoreParens())) {
    return false;
  }
  return var->isImplicit() && var->getType()->isReferenceType() && init &&
         init->isGLValue() && !init->HasSideEffects(ctx);
}

bool IsVaListType(clang::QualType type) {
  for (auto t = type; !t.isNull();) {
    if (auto *adjusted = t->getAs<clang::AdjustedType>()) {
      // Possibly decayed va_list
      t = adjusted->getOriginalType();
      continue;
    } else if (auto *typedef_type = t->getAs<clang::TypedefType>()) {
      // Typedef'ed va_list
      if (auto decl = typedef_type->getDecl()) {
        if (decl->getName().contains("va_list")) {
          return true;
        }
        t = decl->getUnderlyingType();
        continue;
      }
    }
    break;
  }
  return false;
}

static bool IsBuiltinCall(const clang::CallExpr *expr, unsigned id) {
  auto *fn = expr->getDirectCallee();
  return fn && fn->getBuiltinID() == id;
}

bool IsBuiltinVaStart(const clang::CallExpr *expr) {
  return IsBuiltinCall(expr, clang::Builtin::BI__builtin_va_start) ||
         IsBuiltinCall(expr, clang::Builtin::BI__builtin_c23_va_start);
}

bool IsBuiltinVaEnd(const clang::CallExpr *expr) {
  return IsBuiltinCall(expr, clang::Builtin::BI__builtin_va_end);
}

bool IsBuiltinVaCopy(const clang::CallExpr *expr) {
  return IsBuiltinCall(expr, clang::Builtin::BI__builtin_va_copy);
}

void ForEachAddressedVar(
    const clang::APValue &value,
    const std::function<void(const clang::VarDecl *)> &visit) {
  switch (value.getKind()) {
  case clang::APValue::LValue:
    if (auto *decl =
            value.getLValueBase().dyn_cast<const clang::ValueDecl *>()) {
      if (auto *var = clang::dyn_cast<clang::VarDecl>(decl)) {
        visit(var);
      }
    }
    break;
  case clang::APValue::Array:
    for (unsigned i = 0; i < value.getArrayInitializedElts(); ++i) {
      ForEachAddressedVar(value.getArrayInitializedElt(i), visit);
    }
    if (value.hasArrayFiller()) {
      ForEachAddressedVar(value.getArrayFiller(), visit);
    }
    break;
  case clang::APValue::Struct:
    for (unsigned i = 0; i < value.getStructNumBases(); ++i) {
      ForEachAddressedVar(value.getStructBase(i), visit);
    }
    for (unsigned i = 0; i < value.getStructNumFields(); ++i) {
      ForEachAddressedVar(value.getStructField(i), visit);
    }
    break;
  case clang::APValue::Union:
    if (value.getUnionField()) {
      ForEachAddressedVar(value.getUnionValue(), visit);
    }
    break;
  default:
    break;
  }
}

bool IsConstantEvaluatedQuery(const clang::CallExpr *expr) {
  return expr->getBuiltinCallee() ==
             clang::Builtin::BI__builtin_is_constant_evaluated ||
         IsStdDecl(expr->getDirectCallee(), "is_constant_evaluated");
}

namespace {
// Finds whether a function, or one that it calls, tests if it is evaluated at
// compile time.
class ConstantQueryFinder : public ProgramVisitor<ConstantQueryFinder> {
public:
  bool shouldVisitImplicitCode() const { return true; }

  bool Find(const clang::FunctionDecl *function) {
    return Finish([&] { VisitFunction(function); });
  }
  bool Find(const clang::Expr *expr) {
    return Finish([&] { TraverseStmt(const_cast<clang::Expr *>(expr)); });
  }

  bool VisitIfStmt(clang::IfStmt *stmt) {
    found_ |= stmt->isConsteval();
    return !found_;
  }

  bool VisitCallExpr(clang::CallExpr *call) {
    found_ |= IsConstantEvaluatedQuery(call);
    VisitFunction(call->getDirectCallee());
    return !found_;
  }

  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    VisitFunction(expr->getConstructor());
    return !found_;
  }

  bool VisitCXXDefaultInitExpr(clang::CXXDefaultInitExpr *expr) {
    return TraverseStmt(expr->getExpr());
  }

private:
  template <class F> bool Finish(F &&find) {
    found_ = false;
    find();
    if (!found_) {
      without_query_.insert(visited_.begin(), visited_.end());
    }
    visited_.clear();
    return found_;
  }

  void VisitFunction(const clang::FunctionDecl *function) {
    function = function ? function->getDefinition() : nullptr;
    if (found_ || !function || !function->isConstexpr() ||
        without_query_.contains(function) ||
        !visited_.insert(function).second) {
      return;
    }
    if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(function)) {
      for (auto *init : ctor->inits()) {
        TraverseStmt(init->getInit());
      }
    }
    TraverseStmt(function->getBody());
  }

  llvm::DenseSet<const clang::FunctionDecl *> visited_;
  // Those of earlier searches, which found nothing.
  llvm::DenseSet<const clang::FunctionDecl *> without_query_;
  bool found_ = false;
};
} // namespace

bool QueriesConstantEvaluation(const clang::Expr *expr) {
  return ConstantQueryFinder().Find(expr);
}

std::optional<clang::APValue>
GetCompileTimeResult(const clang::ASTContext &ctx,
                     const clang::CallExpr *call) {
  auto *callee = call->getDirectCallee();
  clang::Expr::EvalResult result;
  if (!callee || !callee->isConstexpr() ||
      !callee->getReturnType()->isArithmeticType() ||
      !ConstantQueryFinder().Find(callee) ||
      !call->EvaluateAsConstantExpr(result, ctx) ||
      !(result.Val.isInt() || result.Val.isFloat())) {
    return std::nullopt;
  }
  return result.Val;
}

bool HasConstantEvaluatedInit(const clang::ASTContext &ctx,
                              const clang::VarDecl *decl) {
  return decl->isUsableInConstantExpressions(ctx) ||
         decl->hasConstantInitialization();
}

std::string NormalizeType(std::string type) {
  std::erase_if(type, [](char c) { return std::isspace(c); });
  constexpr std::string_view kLib = "libcc2rs::";
  for (size_t pos; (pos = type.find(kLib)) != std::string::npos;) {
    type.erase(pos, kLib.size());
  }
  return type;
}

// The Rust type of a scalar, some of whose typedefs, such as the one of the
// difference of pointers, have no rule of their own.
static std::string MapScalar(clang::ASTContext &ctx, clang::QualType type) {
  auto mapped = Mapper::Map(ctx, type);
  return mapped.empty() ? Mapper::Map(ctx, type.getCanonicalType()) : mapped;
}

bool NeedsImplicitScalarCast(clang::ASTContext &ctx, clang::QualType from,
                             clang::QualType to) {
  return !from.isNull() && !to.isNull() && from->isIntegerType() &&
         to->isIntegerType() &&
         from.getCanonicalType().getUnqualifiedType() ==
             to.getCanonicalType().getUnqualifiedType() &&
         MapScalar(ctx, from) != MapScalar(ctx, to);
}

clang::QualType GetExprPointee(clang::ASTContext &ctx, const clang::Expr *from,
                               clang::QualType to) {
  // A call like std::move(x) is translated as x, whose type is written with
  // the typedefs that the type of the call loses.
  auto type = IgnoreTransparentStdCall(ctx, from)
                  ->IgnoreImplicit()
                  ->getType()
                  .getNonReferenceType();
  if (to->isReferenceType()) {
    return type;
  }
  if (auto *array = ctx.getAsArrayType(type)) {
    return array->getElementType();
  }
  if (type->isPointerType() || type->isMemberFunctionPointerType()) {
    return type->getPointeeType();
  }
  if (type->isFunctionType()) {
    return type;
  }
  return {};
}

static bool PointeeMappingDiffers(Converter &converter, clang::QualType from,
                                  clang::QualType to) {
  auto &ctx = converter.GetASTContext();
  while (true) {
    if ((from->isPointerType() && to->isPointerType()) ||
        (from->isReferenceType() && to->isReferenceType())) {
      from = from->getPointeeType();
      to = to->getPointeeType();
    } else if (auto *from_array = ctx.getAsArrayType(from),
               *to_array = ctx.getAsArrayType(to);
               from_array && to_array) {
      from = from_array->getElementType();
      to = to_array->getElementType();
    } else {
      break;
    }
  }
  if (auto *from_fn = from->getAs<clang::FunctionProtoType>(),
      *to_fn = to->getAs<clang::FunctionProtoType>();
      from_fn && to_fn && from_fn->getNumParams() == to_fn->getNumParams()) {
    if (PointeeMappingDiffers(converter, from_fn->getReturnType(),
                              to_fn->getReturnType())) {
      return true;
    }
    for (unsigned i = 0; i < from_fn->getNumParams(); ++i) {
      if (PointeeMappingDiffers(converter, from_fn->getParamType(i),
                                to_fn->getParamType(i))) {
        return true;
      }
    }
    return false;
  }
  return from.getCanonicalType().getUnqualifiedType() ==
             to.getCanonicalType().getUnqualifiedType() &&
         Mapper::Map(converter, from) != Mapper::Map(converter, to);
}

bool NeedsImplicitPointeeCast(Converter &converter, const clang::Expr *from,
                              clang::QualType to) {
  auto &ctx = converter.GetASTContext();
  if (!to->isReferenceType() && !to->isPointerType() &&
      !to->isMemberFunctionPointerType()) {
    return false;
  }
  if (to->isReferenceType() &&
      clang::isa<clang::MaterializeTemporaryExpr>(from->IgnoreImpCasts())) {
    return false;
  }
  auto pointee = GetExprPointee(ctx, from, to);
  return !pointee.isNull() &&
         PointeeMappingDiffers(converter, pointee, to->getPointeeType());
}

bool NeedsRefBindingTemp(clang::ASTContext &ctx, const clang::Expr *arg,
                         clang::QualType param_type) {
  if (!param_type->isReferenceType()) {
    return false;
  }
  // Materialize a prvalue into a const lvalue reference:
  //   void foo(const int &) {}
  //   foo(1)
  if (clang::isa<clang::MaterializeTemporaryExpr>(arg)) {
    return true;
  }
  // Not a MaterializeTemporaryExpr: the lvalue arg binds directly because it
  // has the same underlying C type as the param, but the Rust types differ so a
  // temp is still needed for the cast:
  //   void foo(const size_t &) {}     <-- size_t        -> usize
  //   unsigned long x = 1; foo(x);    <-- unsigned long -> u64
  return param_type->getPointeeType().isConstQualified() &&
         NeedsImplicitScalarCast(ctx, arg->IgnoreImplicit()->getType(),
                                 param_type.getNonReferenceType());
}

std::optional<clang::QualType>
GetRefBindingTempType(clang::ASTContext &ctx, const clang::CallExpr *call,
                      unsigned i) {
  auto *decl = call->getCalleeDecl();
  auto *fn = decl ? decl->getAsFunction() : nullptr;
  if (!fn || i >= fn->getNumParams()) {
    return std::nullopt;
  }
  // The object of a call to a member operator is its first argument.
  unsigned arg = i + (clang::isa<clang::CXXOperatorCallExpr>(call) &&
                      clang::isa<clang::CXXMethodDecl>(fn));
  if (arg >= call->getNumArgs()) {
    return std::nullopt;
  }
  auto param_type = fn->getParamDecl(i)->getType();
  if (!NeedsRefBindingTemp(ctx, call->getArg(arg), param_type)) {
    return std::nullopt;
  }
  return param_type;
}

bool TakesTransparentUnion(clang::QualType function_pointer) {
  auto *proto = function_pointer->isFunctionPointerType()
                    ? function_pointer->getPointeeType()
                          ->getAs<clang::FunctionProtoType>()
                    : nullptr;
  return proto && llvm::any_of(proto->param_types(), [](clang::QualType type) {
           auto *record = type->getAsRecordDecl();
           return record && record->hasAttr<clang::TransparentUnionAttr>();
         });
}

clang::Expr *IgnoreTransparentUnion(clang::Expr *expr) {
  auto *literal = clang::dyn_cast<clang::CompoundLiteralExpr>(expr);
  auto *record = literal ? literal->getType()->getAsRecordDecl() : nullptr;
  if (!record || !record->hasAttr<clang::TransparentUnionAttr>()) {
    return expr;
  }
  auto *init = clang::cast<clang::InitListExpr>(literal->getInitializer());
  assert(init->getNumInits() == 1);
  return init->getInit(0);
}

bool IsTypedefMappedType(clang::ASTContext &ctx, clang::QualType type) {
  return MapScalar(ctx, type) != Mapper::Map(ctx, type.getCanonicalType());
}

std::optional<clang::QualType> GetOperandImplicitConversionTarget(
    clang::ASTContext &ctx, const clang::BinaryOperator *op,
    const clang::Expr *operand, const clang::Expr *sibling) {
  if (op->isComparisonOp()) {
    if (NeedsImplicitScalarCast(ctx, operand->getType(), sibling->getType()) &&
        IsTypedefMappedType(ctx, sibling->getType()) &&
        !IsTypedefMappedType(ctx, operand->getType())) {
      return sibling->getType();
    }
    return std::nullopt;
  }
  if ((op->isAdditiveOp() || op->isMultiplicativeOp() || op->isBitwiseOp()) &&
      NeedsImplicitScalarCast(ctx, operand->getType(), op->getType())) {
    return op->getType();
  }
  return std::nullopt;
}

bool IsStdBitCast(const clang::CallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  return callee && callee->getIdentifier() && callee->isInStdNamespace() &&
         callee->getName() == "bit_cast" && expr->getNumArgs() == 1;
}

bool IsTransparentStdCall(clang::ASTContext &ctx, const clang::CallExpr *expr) {
  auto *rule = RuleRegistry::GetExprRule(ctx, expr);
  if (!rule || rule->body.size() != 1 ||
      !RuleRegistry::ReturnsReference(expr) ||
      clang::isa<clang::CXXMemberCallExpr>(expr) || expr->getNumArgs() == 0) {
    return false;
  }
  // The rule returns its argument, or a reference to it.
  auto *operand = rule->refExprOperand();
  auto &body = operand ? *operand : rule->body;
  auto *ph = body.size() == 1
                 ? std::get_if<TranslationRule::PlaceholderFragment>(&body[0])
                 : nullptr;
  return ph && ph->n == 0 &&
         ctx.hasSameUnqualifiedType(expr->getArg(0)->getType(),
                                    expr->getType());
}

const clang::Expr *IgnoreTransparentStdCall(clang::ASTContext &ctx,
                                            const clang::Expr *expr) {
  if (const auto *call =
          clang::dyn_cast<clang::CallExpr>(expr->IgnoreParenImpCasts());
      call && IsTransparentStdCall(ctx, call)) {
    return call->getArg(0);
  }
  return expr;
}

bool MayReferToObject(clang::QualType type) {
  return !(type->isVoidType() || type->isArithmeticType() ||
           type->isEnumeralType() || type->isNullPtrType());
}

bool MayReferToObject(const clang::Expr *expr) {
  return expr->isGLValue() || MayReferToObject(expr->getType());
}

bool IsTemporaryObject(clang::ASTContext &ctx, const clang::Expr *expr) {
  const auto *operand = IgnoreTransparentStdCall(ctx, expr);
  if (operand != expr) {
    return !operand->isGLValue();
  }
  if (clang::isa<clang::MaterializeTemporaryExpr>(expr->IgnoreImpCasts())) {
    return true;
  }
  // An object that is only treated as an rvalue, e.g., one that is returned.
  if (auto *cast = clang::dyn_cast<clang::CastExpr>(expr->IgnoreParens());
      cast && cast->isXValue() && cast->getCastKind() == clang::CK_NoOp) {
    return IsTemporaryObject(ctx, cast->getSubExpr());
  }
  return !expr->isLValue();
}

bool ReinterpretsObject(clang::ASTContext &ctx, const clang::CastExpr *expr) {
  return expr->getCastKind() == clang::CK_LValueBitCast &&
         !ctx.hasSameUnqualifiedType(expr->getType(),
                                     expr->getSubExpr()->getType());
}

bool ContainsVAArgExpr(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    return clang::isa<clang::VAArgExpr>(s);
  });
}

clang::Expr *NormalizeToBool(clang::Expr *expr, clang::ASTContext &ctx) {
  if (expr->getType()->isBooleanType()) {
    return expr;
  }

  // If logical not returns integer, then craft a new logical not that returns
  // bool.
  if (auto bin = clang::dyn_cast<clang::UnaryOperator>(expr)) {
    if (bin->getOpcode() == clang::UO_LNot) {
      return clang::UnaryOperator::Create(
          ctx, bin->getSubExpr(), clang::UO_LNot, ctx.BoolTy, clang::VK_PRValue,
          clang::OK_Ordinary, clang::SourceLocation(), false,
          clang::FPOptionsOverride());
    }
  }

  // Either to pointer -> bool, or int -> bool.
  clang::CastKind cast_kind;
  if (expr->getType()->isPointerType()) {
    cast_kind = clang::CK_PointerToBoolean;
  } else if (expr->getType()->isFloatingType()) {
    cast_kind = clang::CK_FloatingToBoolean;
  } else /* expr->getType()->isIntegerType() */ {
    cast_kind = clang::CK_IntegralToBoolean;
  }

  return clang::ImplicitCastExpr::Create(
      ctx, ctx.BoolTy, cast_kind, expr,
      /*BasePath=*/nullptr, clang::VK_PRValue, clang::FPOptionsOverride());
}

static clang::Stmt *GetLastStmtOfSwitchCase(clang::SwitchCase *c) {
  clang::Stmt *cur = c->getSubStmt();
  while (auto *sc = clang::dyn_cast<clang::SwitchCase>(cur)) {
    cur = sc->getSubStmt();
  }
  return cur;
}

static bool CaseChainHasDefault(clang::SwitchCase *c) {
  for (clang::Stmt *cur = c;;) {
    if (clang::isa<clang::DefaultStmt>(cur)) {
      return true;
    }
    auto *sc = clang::dyn_cast<clang::SwitchCase>(cur);
    if (!sc) {
      return false;
    }
    cur = sc->getSubStmt();
  }
}

static bool SwitchCaseHasFallthrough(clang::Stmt *stmt) {
  if (!stmt) {
    return false;
  }
  if (auto *compound = clang::dyn_cast<clang::CompoundStmt>(stmt)) {
    if (compound->body_empty()) {
      return true;
    }
    return SwitchCaseHasFallthrough(compound->body_back());
  }
  if (auto *attributed = clang::dyn_cast<clang::AttributedStmt>(stmt)) {
    return SwitchCaseHasFallthrough(attributed->getSubStmt());
  }
  if (clang::isa<clang::BreakStmt>(stmt) ||
      clang::isa<clang::ContinueStmt>(stmt) ||
      clang::isa<clang::ReturnStmt>(stmt) ||
      clang::isa<clang::GotoStmt>(stmt)) {
    return false;
  }
  return true;
}

std::vector<SwitchArm> AnalyzeSwitchArms(clang::CompoundStmt *body) {
  std::vector<SwitchArm> arms;
  for (clang::Stmt *s : body->body()) {
    llvm::StringRef label;
    clang::Stmt *inner = s;
    if (auto *outer = clang::dyn_cast<clang::LabelStmt>(inner)) {
      label = outer->getDecl()->getName();
      do {
        inner = clang::cast<clang::LabelStmt>(inner)->getSubStmt();
      } while (clang::isa<clang::LabelStmt>(inner));
    }
    auto *attributed = clang::dyn_cast<clang::AttributedStmt>(inner);
    if (attributed && clang::isa<clang::SwitchCase>(attributed->getSubStmt())) {
      inner = attributed->getSubStmt();
    }

    if (auto *sc = clang::dyn_cast<clang::SwitchCase>(inner)) {
      arms.emplace_back(std::vector<clang::Stmt *>{GetLastStmtOfSwitchCase(sc)},
                        label, sc, CaseChainHasDefault(sc),
                        /*has_fallthrough=*/false,
                        attributed && clang::Stmt::getLikelihood(attributed) ==
                                          clang::Stmt::LH_Unlikely);
    } else if (!arms.empty()) {
      arms.back().body.push_back(s);
    }
  }

  for (SwitchArm &arm : arms) {
    arm.has_fallthrough =
        arm.body.empty() || SwitchCaseHasFallthrough(arm.body.back());
  }
  return arms;
}

const clang::SwitchCase *FindNestedSwitchCase(const clang::SwitchStmt *stmt) {
  llvm::SmallPtrSet<const clang::SwitchCase *, 16> direct;
  for (const clang::Stmt *child :
       clang::cast<clang::CompoundStmt>(stmt->getBody())->body()) {
    while (child) {
      if (auto *label = clang::dyn_cast<clang::LabelStmt>(child)) {
        child = label->getSubStmt();
      } else if (auto *attr = clang::dyn_cast<clang::AttributedStmt>(child)) {
        child = attr->getSubStmt();
      } else if (auto *sc = clang::dyn_cast<clang::SwitchCase>(child)) {
        direct.insert(sc);
        child = sc->getSubStmt();
      } else {
        break;
      }
    }
  }
  for (auto *sc = stmt->getSwitchCaseList(); sc; sc = sc->getNextSwitchCase()) {
    if (!direct.contains(sc)) {
      return sc;
    }
  }
  return nullptr;
}

std::string_view Trim(std::string_view s) {
  auto is_space = [](unsigned char c) { return std::isspace(c); };
  auto b = std::find_if_not(s.begin(), s.end(), is_space);
  auto e = std::find_if_not(s.rbegin(), s.rend(), is_space).base();
  return {b, e};
}

void Unwrap(std::string &s, std::string_view prefix, std::string_view suffix) {
  auto trimmed = Trim(s);
  if (trimmed.starts_with(prefix) && trimmed.ends_with(suffix)) {
    assert(trimmed.size() >= prefix.size() + suffix.size() &&
           "prefix and suffix overlap in s");
    trimmed.remove_prefix(prefix.size());
    trimmed.remove_suffix(suffix.size());
    s = std::string(trimmed);
  }
}

void ReplaceAll(std::string &str, std::string_view from, std::string_view to) {
  size_t pos = 0;
  while ((pos = str.find(from, pos)) != std::string::npos) {
    str.replace(pos, from.size(), to);
    pos += to.size();
  }
}

const char *GetConstCastSuffix(clang::QualType to, clang::QualType from) {
  if (to.isConstQualified() == from.isConstQualified() ||
      to.getCanonicalType().getUnqualifiedType() !=
          from.getCanonicalType().getUnqualifiedType()) {
    return nullptr;
  }
  return to.isConstQualified() ? ".cast_const()" : ".cast_mut()";
}

} // namespace cpp2rust
