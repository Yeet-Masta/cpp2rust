// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include "converter/program_visitor.h"

namespace cpp2rust {
// Replaces expressions in the nodes of the AST that hold them. Derived has a
// method Replace that returns the replacement of a statement, or the same one,
// whose children have been replaced before.
template <typename Derived>
class ExprReplacer : public ProgramVisitor<Derived> {
public:
  bool shouldTraversePostOrder() const { return true; }

  bool VisitStmt(clang::Stmt *stmt) {
    for (auto &child : stmt->children()) {
      if (child) {
        child = Replace(child);
      }
    }
    return true;
  }

  // The other form of a list has its own references to the elements.
  bool VisitInitListExpr(clang::InitListExpr *list) {
    for (auto *form : {list->getSemanticForm(), list->getSyntacticForm()}) {
      if (form && form != list) {
        VisitStmt(form);
      }
    }
    return true;
  }

  bool VisitVarDecl(clang::VarDecl *var) {
    if (!var->hasInit()) {
      return true;
    }
    if (auto *init = var->getInit()) {
      if (auto *replacement = Replace(init); replacement != init) {
        var->setInit(llvm::cast<clang::Expr>(replacement));
      }
    }
    return true;
  }

  bool VisitBindingDecl(clang::BindingDecl *binding) {
    if (auto *expr = binding->getBinding()) {
      if (auto *replacement = Replace(expr); replacement != expr) {
        binding->setBinding(binding->getType(),
                            llvm::cast<clang::Expr>(replacement));
      }
    }
    return true;
  }

private:
  clang::Stmt *Replace(clang::Stmt *stmt) {
    return static_cast<Derived *>(this)->Replace(stmt);
  }
};
} // namespace cpp2rust
