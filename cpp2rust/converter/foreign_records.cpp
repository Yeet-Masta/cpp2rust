// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/foreign_records.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/Basic/SourceManager.h>
#include <llvm/ADT/DenseSet.h>
#include <llvm/ADT/SetVector.h>
#include <llvm/ADT/StringSet.h>

#include "converter/library_uses.h"
#include "converter/mapper.h"
#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
std::vector<clang::RecordDecl *> foreign_records;
llvm::DenseSet<const clang::Decl *> foreign_decls;

class RecordCollector : public ProgramVisitor<RecordCollector> {
public:
  RecordCollector(clang::ASTContext &ctx, Model model)
      : ctx_(ctx), model_(model), library_uses_(ctx) {}

  bool TraverseDecl(clang::Decl *decl) {
    if (decl &&
        !clang::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(decl) &&
        ctx_.getSourceManager().isInSystemHeader(decl->getLocation())) {
      return true;
    }
    if (decl && library_uses_.IsUnused(decl)) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitExpr(clang::Expr *expr) {
    AddType(expr->getType());
    if (!clang::isa<clang::ImplicitCastExpr>(expr)) {
      AddTag(expr->getType());
    }
    return true;
  }

  bool VisitValueDecl(clang::ValueDecl *decl) {
    AddType(decl->getType());
    AddTag(decl->getType());
    return true;
  }

  std::vector<clang::RecordDecl *> TakeRecords() {
    std::vector<clang::RecordDecl *> records;
    for (auto *record : used_) {
      if (!mapped_.contains(record) && IsForeign(record)) {
        records.push_back(record);
      }
    }
    return records;
  }

private:
  void AddType(clang::QualType type) {
    if (type.isNull() || type->isDependentType() ||
        !seen_.insert(type.getAsOpaquePtr()).second) {
      return;
    }
    if (auto *array = type->getAsArrayTypeUnsafe()) {
      AddType(array->getElementType());
      return;
    }
    if (type->isPointerType() || type->isReferenceType()) {
      AddType(type->getPointeeType());
      return;
    }
    if (auto *function = type->getAs<clang::FunctionProtoType>()) {
      AddType(function->getReturnType());
      for (auto param : function->param_types()) {
        AddType(param);
      }
      return;
    }
    auto *record = type->getAsRecordDecl();
    if (!record) {
      return;
    }
    if (auto *spec =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(record)) {
      for (const auto &arg : spec->getTemplateArgs().asArray()) {
        if (arg.getKind() == clang::TemplateArgument::Type) {
          AddType(arg.getAsType());
        }
      }
      return;
    }
    if (IsMapped(type)) {
      mapped_.insert(record->getCanonicalDecl());
      return;
    }
    if (!ctx_.getSourceManager().isInSystemHeader(record->getLocation())) {
      return;
    }
    auto *definition = record->getDefinition();
    used_.insert(definition ? definition : record);
    if (definition) {
      for (auto *field : definition->fields()) {
        AddType(field->getType());
      }
    }
  }

  // Adds the class of an object, unlike that of an argument of a template.
  void AddTag(clang::QualType type) {
    if (type.isNull() || type->isDependentType()) {
      return;
    }
    while (type->isPointerType() || type->isReferenceType()) {
      type = type->getPointeeType();
    }
    auto *record = type->getAsCXXRecordDecl();
    if (!record || !IsTag(record) ||
        !ctx_.getSourceManager().isInSystemHeader(record->getLocation()) ||
        used_.contains(record->getDefinition()) || IsMapped(type)) {
      return;
    }
    used_.insert(record->getDefinition());
    for (auto &base : record->getDefinition()->bases()) {
      AddTag(base.getType());
    }
  }

  // Whether the objects of the class have nothing but their type, like those
  // of std::is_same<T, U>.
  static bool IsTag(const clang::RecordDecl *record) {
    auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record);
    return cxx && cxx->hasDefinition() && cxx->isInStdNamespace() &&
           cxx->isEmpty() && cxx->isTriviallyCopyable() &&
           !cxx->hasUserDeclaredConstructor();
  }

  // Whether the type or a typedef it is an alias of has a rule.
  bool IsMapped(clang::QualType type) const {
    for (;;) {
      if (Mapper::Contains(ctx_, type.getUnqualifiedType())) {
        return true;
      }
      auto next = type.getSingleStepDesugaredType(ctx_);
      if (next == type) {
        return false;
      }
      type = next;
    }
  }

  bool IsForeign(clang::RecordDecl *record) {
    if (!record->isCompleteDefinition()) {
      return model_ == Model::kUnsafe && !record->getDefinition() &&
             IsOfC(record);
    }
    auto [it, inserted] = known_.try_emplace(record, true);
    if (!inserted) {
      return it->second;
    }
    bool is_foreign = (IsOfC(record) || IsTag(record)) &&
                      !IsPartOfMapped(record) &&
                      !record->hasAttr<clang::TransparentUnionAttr>() &&
                      llvm::all_of(record->fields(), [&](auto *field) {
                        return IsForeignField(field->getType());
                      });
    return known_[record] = is_foreign;
  }

  // Whether it is declared in a record that has a rule, which accesses it.
  bool IsPartOfMapped(const clang::RecordDecl *record) const {
    auto *parent =
        clang::dyn_cast<clang::RecordDecl>(record->getLexicalDeclContext());
    return parent && (mapped_.contains(parent->getCanonicalDecl()) ||
                      IsMapped(ctx_.getCanonicalTagType(parent)) ||
                      IsPartOfMapped(parent));
  }

  static bool IsOfC(const clang::RecordDecl *record) {
    auto *context = record->getDeclContext()->getRedeclContext();
    if (!context->isTranslationUnit() &&
        !clang::isa<clang::RecordDecl>(context)) {
      return false;
    }
    auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record);
    return !cxx || !cxx->hasDefinition() ||
           (cxx->isAggregate() && cxx->isPOD() && cxx->getNumBases() == 0 &&
            !cxx->getDescribedClassTemplate());
  }

  bool IsForeignField(clang::QualType type) {
    type = ctx_.getBaseElementType(type);
    if (IsMapped(type)) {
      return true;
    }
    if (type->isPointerType()) {
      // The functions of Rust have another ABI.
      return !type->isFunctionPointerType();
    }
    if (auto *record = type->getAsRecordDecl()) {
      auto *definition = record->getDefinition();
      return definition &&
             ctx_.getSourceManager().isInSystemHeader(
                 definition->getLocation()) &&
             IsForeign(definition);
    }
    return type->isIntegralOrEnumerationType() ||
           type->isSpecificBuiltinType(clang::BuiltinType::Float) ||
           type->isSpecificBuiltinType(clang::BuiltinType::Double);
  }

  clang::ASTContext &ctx_;
  Model model_;
  LibraryUses library_uses_;
  llvm::DenseSet<void *> seen_;
  llvm::SetVector<clang::RecordDecl *> used_;
  llvm::DenseSet<const clang::Decl *> mapped_;
  llvm::DenseMap<const clang::RecordDecl *, bool> known_;
};
} // namespace

void CollectForeignRecords(clang::ASTContext &ctx, Model model) {
  RecordCollector collector(ctx, model);
  collector.TraverseDecl(ctx.getTranslationUnitDecl());
  foreign_records = collector.TakeRecords();
  foreign_decls.clear();
  for (auto *record : foreign_records) {
    foreign_decls.insert(record->getCanonicalDecl());
  }
}

void ForgetForeignRecords() {
  foreign_records.clear();
  foreign_decls.clear();
}

const std::vector<clang::RecordDecl *> &GetForeignRecords() {
  return foreign_records;
}

bool IsForeignRecordOrMember(const clang::Decl *decl) {
  if (foreign_decls.empty()) {
    return false;
  }
  if (!clang::isa<clang::RecordDecl>(decl)) {
    decl = clang::dyn_cast<clang::RecordDecl>(decl->getDeclContext());
  }
  return decl && foreign_decls.contains(decl->getCanonicalDecl());
}

static bool HasPointers(const clang::RecordDecl *record) {
  const auto &ctx = record->getASTContext();
  return llvm::any_of(record->fields(), [&](auto *field) {
    auto type = ctx.getBaseElementType(field->getType());
    if (auto *member = type->getAsRecordDecl()) {
      return HasPointers(member->getDefinitionOrSelf());
    }
    // The functions of C don't use the pointer of a union, such as that of
    // epoll_data.
    return type->isPointerType() &&
           !(record->isUnion() && type->isVoidPointerType());
  });
}

bool HasForeignBytes(const clang::RecordDecl *record) {
  // The structs of the runtime for which it uses foreign_struct!.
  static const llvm::StringSet<> runtime_structs = {
      "in6_addr",    "in_addr",      "pollfd",           "sockaddr",
      "sockaddr_in", "sockaddr_in6", "sockaddr_storage", "sockaddr_un",
      "termios",     "timespec",     "timeval",          "winsize"};
  bool is_foreign = IsForeignRecordOrMember(record) ||
                    runtime_structs.contains(record->getName());
  return is_foreign && record->isCompleteDefinition() && !HasPointers(record);
}
} // namespace cpp2rust
