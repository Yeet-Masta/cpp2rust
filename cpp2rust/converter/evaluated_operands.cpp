// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/evaluated_operands.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/ExprCXX.h>

#include "converter/expr_replacer.h"

namespace cpp2rust {
namespace {
class OperandVisitor : public ExprReplacer<OperandVisitor> {
public:
  explicit OperandVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  clang::Stmt *Replace(clang::Stmt *stmt) {
    auto *expr = llvm::dyn_cast<clang::Expr>(stmt);
    if (!expr || expr->isTypeDependent()) {
      return stmt;
    }
    if (auto *call = llvm::dyn_cast<clang::CallExpr>(expr)) {
      return ReplaceCall(call);
    }
    if (auto *member = llvm::dyn_cast<clang::MemberExpr>(expr);
        member && IsUnusedObject(member) &&
        !llvm::isa<clang::FunctionDecl>(member->getMemberDecl())) {
      return MakeSequence(member->getBase(), MakeRef(member));
    }
    if (auto *cast = llvm::dyn_cast<clang::CastExpr>(expr)) {
      return ReplaceCast(cast);
    }
    if (auto *subscript = llvm::dyn_cast<clang::ArraySubscriptExpr>(expr)) {
      return ReplaceSubscript(subscript);
    }
    return stmt;
  }

private:
  clang::Expr *ReplaceCall(clang::CallExpr *call) {
    // The operand of a static operator is not passed.
    auto *method =
        llvm::dyn_cast_or_null<clang::CXXMethodDecl>(call->getDirectCallee());
    if (llvm::isa<clang::CXXOperatorCallExpr>(call) && method &&
        method->isStatic() && call->getArg(0)->HasSideEffects(ctx_)) {
      return MakeSequence(call->getArg(0), call);
    }
    auto *member =
        llvm::dyn_cast<clang::MemberExpr>(call->getCallee()->IgnoreImpCasts());
    if (!member || !IsUnusedObject(member)) {
      return call;
    }
    auto *callee = MakeRef(member);
    call->setCallee(clang::ImplicitCastExpr::Create(
        ctx_, ctx_.getPointerType(callee->getType()),
        clang::CK_FunctionToPointerDecay, callee, /*BasePath=*/nullptr,
        clang::VK_PRValue, clang::FPOptionsOverride()));
    return MakeSequence(member->getBase(), call);
  }

  clang::Expr *ReplaceCast(clang::CastExpr *cast) {
    auto *operand = cast->getSubExpr();
    if ((cast->getCastKind() != clang::CK_NullToPointer &&
         cast->getCastKind() != clang::CK_NullToMemberPointer) ||
        !operand->HasSideEffects(ctx_)) {
      return cast;
    }
    cast->setSubExpr(new (ctx_) clang::CXXNullPtrLiteralExpr(
        ctx_.NullPtrTy, operand->getEndLoc()));
    return MakeSequence(operand, cast);
  }

  // The index of i[p] is evaluated first, as in *(i + p).
  clang::Expr *ReplaceSubscript(clang::ArraySubscriptExpr *subscript) {
    auto *index = subscript->getLHS();
    auto *pointer = subscript->getRHS();
    if (index->isTypeDependent() || pointer->isTypeDependent() ||
        !index->getType()->isIntegralOrEnumerationType() ||
        !index->HasSideEffects(ctx_) || !pointer->HasSideEffects(ctx_)) {
      return subscript;
    }
    auto loc = subscript->getBeginLoc();
    auto *address = clang::BinaryOperator::Create(
        ctx_, index, pointer, clang::BO_Add, pointer->getType(),
        clang::VK_PRValue, clang::OK_Ordinary, loc, clang::FPOptionsOverride());
    return clang::UnaryOperator::Create(
        ctx_, new (ctx_) clang::ParenExpr(loc, loc, address), clang::UO_Deref,
        subscript->getType(), clang::VK_LValue, subscript->getObjectKind(), loc,
        /*CanOverflow=*/false, clang::FPOptionsOverride());
  }

  bool IsUnusedObject(const clang::MemberExpr *member) const {
    return !member->getMemberDecl()->isCXXInstanceMember() &&
           member->getBase()->HasSideEffects(ctx_);
  }

  clang::Expr *MakeRef(clang::MemberExpr *member) {
    return clang::DeclRefExpr::Create(
        ctx_, clang::NestedNameSpecifierLoc(), clang::SourceLocation(),
        member->getMemberDecl(), /*RefersToEnclosingVariableOrCapture=*/false,
        member->getMemberNameInfo(), member->getType(), member->getValueKind());
  }

  // The replaced expression may be a full-expression with the temporaries of
  // both parts.
  clang::Expr *MakeSequence(clang::Expr *first, clang::Expr *second) {
    // A value that isn't used doesn't need to be computed.
    while (auto *comma =
               llvm::dyn_cast<clang::BinaryOperator>(first->IgnoreParens())) {
      if (comma->getOpcode() != clang::BO_Comma ||
          comma->getRHS()->HasSideEffects(ctx_)) {
        break;
      }
      first = comma->getLHS();
    }
    auto loc = first->getBeginLoc();
    auto *comma = clang::BinaryOperator::Create(
        ctx_, first, second, clang::BO_Comma, second->getType(),
        second->getValueKind(), second->getObjectKind(), loc,
        clang::FPOptionsOverride());
    return new (ctx_) clang::ParenExpr(loc, second->getEndLoc(), comma);
  }

  clang::ASTContext &ctx_;
};
} // namespace

void SeparateUnusedOperands(clang::ASTContext &ctx) {
  OperandVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
}
} // namespace cpp2rust
