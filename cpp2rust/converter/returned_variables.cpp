// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/returned_variables.h"

#include <clang/AST/StmtCXX.h>
#include <llvm/ADT/DenseSet.h>

#include "converter/converter_lib.h"
#include "converter/jumps.h"
#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
llvm::DenseSet<const clang::VarDecl *> returned_variables;

class ReturnVisitor : public ProgramVisitor<ReturnVisitor> {
public:
  explicit ReturnVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitLambdaBody() const { return true; }

  bool VisitReturnStmt(clang::ReturnStmt *stmt) {
    auto *var = const_cast<clang::VarDecl *>(stmt->getNRVOCandidate());
    if (!var || !var->isNRVOVariable() || var->isStaticLocal() ||
        clang::isa<clang::ParmVarDecl, clang::DecompositionDecl>(var)) {
      return true;
    }
    auto *function =
        clang::dyn_cast<clang::FunctionDecl>(var->getDeclContext());
    if (function && !function->isDependentContext() &&
        !clang::isa_and_nonnull<clang::CoroutineBodyStmt>(
            function->getBody()) &&
        UsesReturnSlot(var->getType()) &&
        IsUserDefinedDecl(var->getType()->getAsCXXRecordDecl()) &&
        ctx_.hasSameUnqualifiedType(var->getType(),
                                    function->getReturnType())) {
      variables_.insert(var);
    }
    return true;
  }

  // The variables declared before the blocks that jumps enter are initialized
  // later.
  bool VisitStmt(clang::Stmt *stmt) {
    if (IsGotoBlock(stmt)) {
      for (auto *var : GetHoistedVars(stmt)) {
        hoisted_.insert(var);
      }
    }
    return true;
  }

  void Bind() {
    for (auto *var : variables_) {
      if (!hoisted_.contains(var)) {
        var->setType(ctx_.getLValueReferenceType(var->getType()));
        // Its initializer isn't that of a reference.
        var->ensureEvaluatedStmt()->WasEvaluated = true;
        returned_variables.insert(var);
      }
    }
  }

private:
  clang::ASTContext &ctx_;
  llvm::DenseSet<clang::VarDecl *> variables_;
  llvm::DenseSet<const clang::VarDecl *> hoisted_;
};
} // namespace

void BindReturnedVariables(clang::ASTContext &ctx) {
  returned_variables.clear();
  ReturnVisitor visitor(ctx);
  visitor.TraverseDecl(ctx.getTranslationUnitDecl());
  visitor.Bind();
}

bool IsReturnedVariable(const clang::VarDecl *var) {
  return returned_variables.contains(var);
}
} // namespace cpp2rust
