// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/library_uses.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/AST/ExprCXX.h>
#include <clang/Basic/SourceManager.h>

#include <vector>

#include "converter/program_visitor.h"
#include "translated_headers.h"

namespace cpp2rust {
bool IsInLibraryHeader(const clang::Decl *decl) {
  return IsInLibraryHeader(decl->getASTContext().getSourceManager(),
                           decl->getLocation());
}

bool IsInLibraryHeader(const clang::SourceManager &src_mgr,
                       clang::SourceLocation loc) {
  if (loc.isInvalid() || src_mgr.isInSystemHeader(loc)) {
    return false;
  }
  auto file = src_mgr.getFilename(src_mgr.getExpansionLoc(loc));
  if (file.empty()) {
    // The library.h files of the rules.
    return src_mgr.getBufferName(src_mgr.getExpansionLoc(loc)) ==
           kRuleLibraryBuffer;
  }
  return file.starts_with(LIBRARY_INCLUDE_DIR "/") ||
         file.starts_with(STREAMS_INCLUDE_DIR "/") ||
         TranslatedHeaders::Contains(file);
}

namespace {
// Whether the declaration isn't translated with a class. A friend defined in a
// class isn't, nor is a member defined out of it.
bool IsOutsideClass(const clang::Decl *decl) {
  return decl->getDeclContext()->getRedeclContext()->isFileContext() ||
         decl->getLexicalDeclContext()->getRedeclContext()->isFileContext();
}

class UseVisitor : public ProgramVisitor<UseVisitor> {
public:
  explicit UseVisitor(llvm::DenseSet<const clang::Decl *> &used)
      : used_(used) {}

  bool shouldVisitImplicitCode() const { return true; }

  void Run(clang::ASTContext &ctx) {
    CollectOperators(*ctx.getTranslationUnitDecl());
    TraverseDecl(ctx.getTranslationUnitDecl());
    for (auto *ns : ctx.getTranslationUnitDecl()->lookup(
             &ctx.Idents.get(kRequirementsNamespace))) {
      for (auto *part : llvm::cast<clang::NamespaceDecl>(ns)->redecls()) {
        AddRequirements(*part);
      }
    }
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
    // A header of the system may include others in extern "C++" {}.
    if (!decl ||
        clang::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(decl)) {
      return RecursiveASTVisitor::TraverseDecl(decl);
    }
    const auto &src_mgr = decl->getASTContext().getSourceManager();
    if (src_mgr.isInSystemHeader(decl->getLocation())) {
      return true;
    }
    // The members of a class are translated with it.
    if (IsOutsideClass(decl) && IsInLibraryHeader(decl)) {
      return true;
    }
    // The classes of a partial specialization are among those of its template.
    if (auto *partial =
            llvm::dyn_cast<clang::ClassTemplatePartialSpecializationDecl>(decl);
        partial && IsInLibraryHeader(partial->getSpecializedTemplate())) {
      for (auto *spec : partial->getSpecializedTemplate()->specializations()) {
        if (spec->getSpecializedTemplateOrPartial()
                .dyn_cast<clang::ClassTemplatePartialSpecializationDecl *>() ==
            partial) {
          pending_.push_back(spec);
        }
      }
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

  // The clean-up function of a variable is called without an expression.
  bool VisitVarDecl(clang::VarDecl *var) {
    if (auto *attr = var->getAttr<clang::CleanupAttr>()) {
      AddDecl(attr->getFunctionDecl());
    }
    return true;
  }

  bool VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
    if (decl->hasDefinition()) {
      for (const auto &base : decl->getDefinition()->bases()) {
        AddType(base.getType());
      }
      for (auto *method : decl->getDefinition()->methods()) {
        auto *definition = method->getDefinition();
        if (definition && definition->isOutOfLine() &&
            IsInLibraryHeader(definition)) {
          pending_.push_back(definition);
        }
      }
      for (auto *member : decl->getDefinition()->decls()) {
        auto *tmpl = llvm::dyn_cast<clang::FunctionTemplateDecl>(member);
        if (!tmpl || !IsInLibraryHeader(tmpl)) {
          continue;
        }
        for (auto *spec : tmpl->specializations()) {
          auto *definition = spec->getDefinition();
          if (definition && definition->isOutOfLine()) {
            pending_.push_back(definition);
          }
        }
      }
    }
    return true;
  }

  // The functions that a class defines as friends are translated with it.
  bool VisitFriendDecl(clang::FriendDecl *decl) {
    auto *friend_decl = decl->getFriendDecl();
    if (auto *fn = llvm::dyn_cast_or_null<clang::FunctionDecl>(friend_decl)) {
      AddFriend(fn);
    } else if (auto *tmpl = llvm::dyn_cast_or_null<clang::FunctionTemplateDecl>(
                   friend_decl)) {
      for (auto *spec : tmpl->specializations()) {
        AddFriend(spec);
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
  // The functions of the requirements are translated as those of traits.
  void AddRequirements(const clang::NamespaceDecl &parent) {
    for (auto *decl : parent.decls()) {
      if (auto *ns = llvm::dyn_cast<clang::NamespaceDecl>(decl)) {
        AddRequirements(*ns);
      } else if (auto *tmpl =
                     llvm::dyn_cast<clang::FunctionTemplateDecl>(decl)) {
        for (auto *spec : tmpl->specializations()) {
          if (spec->hasBody()) {
            TraverseStmt(spec->getBody());
          }
        }
      }
    }
  }

  // The traits of a class call its operators, though the program may not.
  void CollectOperators(const clang::DeclContext &parent) {
    for (auto *context : parent.decls()) {
      if (auto *linkage = llvm::dyn_cast<clang::LinkageSpecDecl>(context)) {
        CollectOperators(*linkage);
        continue;
      }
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
    if (auto *constant = llvm::dyn_cast<clang::EnumConstantDecl>(decl)) {
      AddTag(llvm::cast<clang::EnumDecl>(constant->getDeclContext()));
      return;
    }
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

  void AddFriend(clang::FunctionDecl *fn) {
    if (!fn->isDependentContext() && fn->isThisDeclarationADefinition()) {
      Require(fn);
    }
  }

  void AddRecord(clang::CXXRecordDecl *record) { AddTag(record); }

  void AddTag(clang::TagDecl *decl) {
    if (auto *definition = decl->getDefinition()) {
      decl = definition;
    }
    while (auto *outer =
               llvm::dyn_cast<clang::CXXRecordDecl>(decl->getDeclContext())) {
      decl = outer;
    }
    Require(decl);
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
      // Such as an enum, or a struct of C.
      if (auto *tag = type->getAsTagDecl()) {
        AddTag(tag);
      }
      return;
    }
    AddRecord(record);
    if (auto *spec =
            llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(record)) {
      AddArguments(*spec->getSpecializedTemplate()->getTemplateParameters(),
                   spec->getTemplateArgs().asArray(), IsInLibraryHeader(spec));
    }
  }

  void AddArguments(const clang::TemplateParameterList &params,
                    llvm::ArrayRef<clang::TemplateArgument> args,
                    bool is_library) {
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
      if (!is_library || !param || !param->hasDefaultArgument()) {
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
  return llvm::isa<clang::FunctionDecl, clang::TagDecl, clang::VarDecl>(decl) &&
         IsInLibraryHeader(decl);
}

bool LibraryUses::IsUnused(const clang::Decl *decl) const {
  if (!IsCandidate(decl)) {
    return false;
  }
  // A member is used with its class.
  while (auto *record =
             llvm::dyn_cast<clang::CXXRecordDecl>(decl->getDeclContext())) {
    decl = record;
  }
  return decl->getDeclContext()->getRedeclContext()->isFileContext() &&
         !used_.contains(decl->getCanonicalDecl());
}
} // namespace cpp2rust
