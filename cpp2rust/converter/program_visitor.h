// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ExprCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>

namespace cpp2rust {
// Visits all the code that is translated: also that of the instantiations of
// templates and of generic lambdas.
template <typename Derived>
class ProgramVisitor : public clang::RecursiveASTVisitor<Derived> {
public:
  bool shouldVisitTemplateInstantiations() const { return true; }

  bool TraverseLambdaExpr(clang::LambdaExpr *expr) {
    if (!clang::RecursiveASTVisitor<Derived>::TraverseLambdaExpr(expr)) {
      return false;
    }
    auto *generic = expr->getLambdaClass()->getDependentLambdaCallOperator();
    if (!generic) {
      return true;
    }
    for (auto *instance : generic->specializations()) {
      if (instance->hasBody() &&
          !static_cast<Derived *>(this)->TraverseDecl(instance)) {
        return false;
      }
    }
    return true;
  }
};
} // namespace cpp2rust
