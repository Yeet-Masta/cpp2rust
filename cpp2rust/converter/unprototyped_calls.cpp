// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/unprototyped_calls.h"

#include <clang/AST/Expr.h>
#include <clang/AST/RecursiveASTVisitor.h>

#include <algorithm>
#include <optional>

namespace cpp2rust {
namespace {
class CallVisitor : public clang::RecursiveASTVisitor<CallVisitor> {
public:
  explicit CallVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool VisitCallExpr(clang::CallExpr *call) {
    auto *callee = call->getDirectCallee();
    if (!callee || call->getCallee()
                       ->getType()
                       ->getPointeeType()
                       ->getAs<clang::FunctionProtoType>()) {
      return true;
    }
    auto *function = callee->getDefinition();
    if (!function) {
      return true;
    }
    auto count = std::min(call->getNumArgs(), function->getNumParams());
    for (unsigned i = 0; i < count; ++i) {
      auto *arg = call->getArg(i);
      auto type = function->getParamDecl(i)->getType().getUnqualifiedType();
      auto kind = GetCast(arg->getType(), type);
      if (kind && !ctx_.hasSameUnqualifiedType(arg->getType(), type)) {
        call->setArg(i, clang::ImplicitCastExpr::Create(
                            ctx_, type, *kind, arg, nullptr, clang::VK_PRValue,
                            clang::FPOptionsOverride()));
      }
    }
    return true;
  }

private:
  static std::optional<clang::CastKind> GetCast(clang::QualType from,
                                                clang::QualType to) {
    if (from->isIntegralOrEnumerationType() && to->isBooleanType()) {
      return clang::CK_IntegralToBoolean;
    }
    if (from->isIntegralOrEnumerationType() &&
        to->isIntegralOrEnumerationType()) {
      return clang::CK_IntegralCast;
    }
    if (from->isRealFloatingType() && to->isRealFloatingType()) {
      return clang::CK_FloatingCast;
    }
    if (from->isPointerType() && to->isPointerType()) {
      return clang::CK_BitCast;
    }
    return std::nullopt;
  }

  clang::ASTContext &ctx_;
};
} // namespace

void ConvertUnprototypedArguments(clang::ASTContext &ctx) {
  if (!ctx.getLangOpts().CPlusPlus) {
    CallVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
  }
}
} // namespace cpp2rust
