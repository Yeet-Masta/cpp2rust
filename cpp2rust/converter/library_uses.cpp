// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/library_uses.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/AST/ExprCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Basic/SourceManager.h>

#include <vector>

namespace cpp2rust {
bool IsInLibraryHeader(const clang::Decl *decl) {
  const auto &src_mgr = decl->getASTContext().getSourceManager();
  auto loc = decl->getLocation();
  if (loc.isInvalid() || src_mgr.isInSystemHeader(loc)) {
    return false;
  }
  auto file = src_mgr.getFilename(src_mgr.getExpansionLoc(loc));
  if (file.empty()) {
    // The library.h files of the rules.
    return src_mgr.getBufferName(src_mgr.getExpansionLoc(loc)) ==
           kRuleLibraryBuffer;
  }
  return file.starts_with(LIBRARY_INCLUDE_DIR "/");
}

namespace {
class UseVisitor : public clang::RecursiveASTVisitor<UseVisitor> {
public:
  explicit UseVisitor(llvm::DenseSet<const clang::Decl *> &used)
      : used_(used) {}

  bool shouldVisitTemplateInstantiations() const { return true; }
  bool shouldVisitImplicitCode() const { return true; }

  void Run(clang::ASTContext &ctx) {
    CollectOperators(ctx);
    TraverseDecl(ctx.getTranslationUnitDecl());
    do {
      while (!pending_.empty()) {
        auto *decl = pending_.back();
        pending_.pop_back();
        RecursiveASTVisitor::TraverseDecl(decl);
      }
      RequireOperators();
    } while (!pending_.empty());
  }

  bool TraverseDecl(clang::Decl *decl) {
    if (!decl || clang::isa<clang::TranslationUnitDecl>(decl)) {
      return RecursiveASTVisitor::TraverseDecl(decl);
    }
    const auto &src_mgr = decl->getASTContext().getSourceManager();
    if (src_mgr.isInSystemHeader(decl->getLocation())) {
      return true;
    }
    // The members of a class are translated with it.
    if (decl->getDeclContext()->isFileContext() && IsInLibraryHeader(decl)) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitExpr(clang::Expr *expr) {
    AddType(expr->getType());
    return true;
  }

  bool VisitValueDecl(clang::ValueDecl *decl) {
    AddType(decl->getType());
    return true;
  }

  bool VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
    if (decl->hasDefinition()) {
      for (const auto &base : decl->getDefinition()->bases()) {
        AddType(base.getType());
      }
    }
    return true;
  }

  bool VisitUnaryExprOrTypeTraitExpr(clang::UnaryExprOrTypeTraitExpr *expr) {
    AddType(expr->getTypeOfArgument());
    return true;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    AddDecl(expr->getDecl());
    return true;
  }

  bool VisitMemberExpr(clang::MemberExpr *expr) {
    AddDecl(expr->getMemberDecl());
    return true;
  }

  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    AddDecl(expr->getConstructor());
    return true;
  }

private:
  // The traits of a class call its operators, though the program may not.
  void CollectOperators(clang::ASTContext &ctx) {
    for (auto *context : ctx.getTranslationUnitDecl()->decls()) {
      auto *ns = llvm::dyn_cast<clang::NamespaceDecl>(context);
      if (!ns || !ns->isStdNamespace()) {
        continue;
      }
      for (auto *decl : ns->decls()) {
        auto *tmpl = llvm::dyn_cast<clang::FunctionTemplateDecl>(decl);
        if (!tmpl || !tmpl->getTemplatedDecl()->isOverloadedOperator() ||
            !tmpl->isThisDeclarationADefinition() || !IsInLibraryHeader(tmpl)) {
          continue;
        }
        for (auto *spec : tmpl->specializations()) {
          if (spec->hasBody()) {
            operators_.push_back(spec);
          }
        }
      }
    }
  }

  void RequireOperators() {
    for (auto *function : operators_) {
      if (llvm::all_of(function->parameters(), [&](const auto *param) {
            auto *record =
                param->getType().getNonReferenceType()->getAsCXXRecordDecl();
            return record && used_.contains(record->getCanonicalDecl());
          })) {
        Require(function);
      }
    }
  }

  void AddDecl(clang::Decl *decl) {
    if (auto *record =
            llvm::dyn_cast<clang::CXXRecordDecl>(decl->getDeclContext())) {
      // An inherited constructor or a static member function has no object.
      AddRecord(record);
      return;
    }
    if (auto *fn = llvm::dyn_cast<clang::FunctionDecl>(decl)) {
      if (auto *definition = fn->getDefinition()) {
        decl = definition;
      }
    } else if (auto *var = llvm::dyn_cast<clang::VarDecl>(decl)) {
      if (auto *definition = var->getDefinition()) {
        decl = definition;
      }
    }
    Require(decl);
  }

  void Require(clang::Decl *decl) {
    if (IsInLibraryHeader(decl) &&
        used_.insert(decl->getCanonicalDecl()).second) {
      pending_.push_back(decl);
    }
  }

  void AddRecord(clang::CXXRecordDecl *record) {
    if (auto *definition = record->getDefinition()) {
      record = definition;
    }
    while (auto *outer =
               llvm::dyn_cast<clang::CXXRecordDecl>(record->getDeclContext())) {
      record = outer;
    }
    Require(record);
  }

  void AddType(clang::QualType type) {
    if (type.isNull() || type->isDependentType()) {
      return;
    }
    type = type.getCanonicalType();
    if (!seen_.insert(type.getTypePtr()).second) {
      return;
    }
    if (auto *array = type->getAsArrayTypeUnsafe()) {
      AddType(array->getElementType());
      return;
    }
    if (auto *member = type->getAs<clang::MemberPointerType>()) {
      if (auto *record = member->getMostRecentCXXRecordDecl()) {
        AddRecord(record);
      }
      AddType(member->getPointeeType());
      return;
    }
    if (type->isPointerType() || type->isReferenceType()) {
      AddType(type->getPointeeType());
      return;
    }
    if (auto *fn = type->getAs<clang::FunctionProtoType>()) {
      AddType(fn->getReturnType());
      for (auto param : fn->param_types()) {
        AddType(param);
      }
      return;
    }
    auto *record = type->getAsCXXRecordDecl();
    if (!record) {
      return;
    }
    AddRecord(record);
    if (auto *spec =
            llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(record)) {
      AddArguments(*spec->getSpecializedTemplate()->getTemplateParameters(),
                   spec->getTemplateArgs().asArray());
    }
  }

  void AddArguments(const clang::TemplateParameterList &params,
                    llvm::ArrayRef<clang::TemplateArgument> args) {
    for (size_t i = 0; i < args.size(); ++i) {
      if (args[i].getKind() == clang::TemplateArgument::Pack) {
        for (const auto &arg : args[i].pack_elements()) {
          if (arg.getKind() == clang::TemplateArgument::Type) {
            AddType(arg.getAsType());
          }
        }
        continue;
      }
      if (args[i].getKind() != clang::TemplateArgument::Type) {
        continue;
      }
      // The policies of a library container, such as its std::less, aren't part
      // of its translation unless it uses them.
      auto *param =
          i < params.size()
              ? llvm::dyn_cast<clang::TemplateTypeParmDecl>(params.getParam(i))
              : nullptr;
      if (!param || !param->hasDefaultArgument()) {
        AddType(args[i].getAsType());
      }
    }
  }

  llvm::DenseSet<const clang::Decl *> &used_;
  llvm::DenseSet<const clang::Type *> seen_;
  std::vector<clang::Decl *> pending_;
  std::vector<clang::FunctionDecl *> operators_;
};
} // namespace

LibraryUses::LibraryUses(clang::ASTContext &ctx) { UseVisitor(used_).Run(ctx); }

bool LibraryUses::IsCandidate(const clang::Decl *decl) {
  return llvm::isa<clang::FunctionDecl, clang::RecordDecl, clang::VarDecl>(
             decl) &&
         decl->getDeclContext()->isFileContext() && IsInLibraryHeader(decl);
}

bool LibraryUses::IsUnused(const clang::Decl *decl) const {
  return IsCandidate(decl) && !used_.contains(decl->getCanonicalDecl());
}
} // namespace cpp2rust
