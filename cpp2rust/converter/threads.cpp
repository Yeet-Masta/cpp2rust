// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/threads.h"

#include <clang/AST/Expr.h>
#include <clang/AST/RecursiveASTVisitor.h>

namespace cpp2rust {
namespace {
class ThreadVisitor : public clang::RecursiveASTVisitor<ThreadVisitor> {
public:
  bool TraverseDecl(clang::Decl *decl) {
    // The wrappers of the standard library, which are in most programs.
    if (auto *function = llvm::dyn_cast_or_null<clang::FunctionDecl>(decl);
        function && function->getIdentifier() &&
        function->getName().starts_with("__gthread_")) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    auto *function = llvm::dyn_cast<clang::FunctionDecl>(expr->getDecl());
    found_ = function && function->getIdentifier() &&
             function->getName() == "pthread_create";
    return !found_;
  }

  bool Found() const { return found_; }

private:
  bool found_ = false;
};

bool uses_threads = false;
} // namespace

void CollectThreads(clang::ASTContext &ctx) {
  ThreadVisitor visitor;
  visitor.TraverseDecl(ctx.getTranslationUnitDecl());
  uses_threads |= visitor.Found();
}

bool UsesThreads() { return uses_threads; }

bool IsThreadLocal(const clang::VarDecl *decl) {
  return UsesThreads() && decl &&
         decl->getTLSKind() != clang::VarDecl::TLS_None;
}
} // namespace cpp2rust
