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
    auto type = call->getCallee()->getType()->getPointeeType();
    auto *function_type =
        type.isNull() ? nullptr : type->getAs<clang::FunctionNoProtoType>();
    auto *callee = call->getDirectCallee();
    auto *function = callee ? callee->getDefinition() : nullptr;
    // The arguments of an old definition are promoted.
    if (!function_type && (!function || function->hasWrittenPrototype())) {
      return true;
    }
    if (!callee) {
      // Call the pointer as one to a function that takes the arguments.
      llvm::SmallVector<clang::QualType> types;
      for (auto *arg : call->arguments()) {
        types.push_back(arg->getType().getUnqualifiedType());
      }
      auto pointer = ctx_.getPointerType(
          ctx_.getFunctionType(function_type->getReturnType(), types, {}));
      auto loc = call->getCallee()->getExprLoc();
      call->setCallee(clang::CStyleCastExpr::Create(
          ctx_, pointer, clang::VK_PRValue, clang::CK_BitCast,
          call->getCallee(), nullptr, clang::FPOptionsOverride(),
          ctx_.getTrivialTypeSourceInfo(pointer, loc), loc, loc));
      return true;
    }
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
    if (from->isComplexType() && to->isComplexType()) {
      return clang::CK_FloatingComplexCast;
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
