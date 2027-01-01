// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/array_lengths.h"

#include <clang/Sema/Lookup.h>

#include "converter/exceptions.h"
#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
class LengthVisitor : public ProgramVisitor<LengthVisitor> {
public:
  LengthVisitor(clang::Sema &sema, clang::FunctionDecl *check)
      : sema_(sema), check_(check) {}

  bool VisitCXXNewExpr(clang::CXXNewExpr *expr) {
    auto size = expr->getArraySize();
    if (!size || !*size || (*size)->isInstantiationDependent() ||
        (*size)->isValueDependent()) {
      return true;
    }
    // The length is converted to the type of the size of an object.
    auto *length = (*size)->IgnoreImpCasts();
    if (!length->getType()->isSignedIntegerOrEnumerationType() ||
        length->isIntegerConstantExpr(sema_.Context)) {
      return true;
    }
    auto loc = length->getBeginLoc();
    auto *callee = sema_.BuildDeclRefExpr(check_, check_->getType(),
                                          clang::VK_LValue, loc);
    clang::Expr *args[] = {length};
    auto call = sema_.BuildCallExpr(nullptr, callee, loc, args, loc);
    if (!call.isInvalid()) {
      // The length is the first operand.
      *expr->child_begin() =
          sema_
              .ImpCastExprToType(call.get(), (*size)->getType(),
                                 clang::CK_IntegralCast)
              .get();
    }
    return true;
  }

private:
  clang::Sema &sema_;
  clang::FunctionDecl *check_;
};
} // namespace

void CheckArrayLengths(clang::Sema &sema) {
  auto *std = sema.getStdNamespace();
  if (!CatchesExceptions() || !std) {
    return;
  }
  clang::LookupResult result(
      sema, &sema.Context.Idents.get("__cpp2rust_array_length"),
      clang::SourceLocation(), clang::Sema::LookupOrdinaryName);
  result.suppressDiagnostics();
  sema.LookupQualifiedName(result, std);
  if (auto *check = result.getAsSingle<clang::FunctionDecl>()) {
    LengthVisitor(sema, check)
        .TraverseDecl(sema.Context.getTranslationUnitDecl());
  }
}
} // namespace cpp2rust
