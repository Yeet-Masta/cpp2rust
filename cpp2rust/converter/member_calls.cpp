// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/member_calls.h"

#include <clang/AST/ExprCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>

#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
class MemberCallRewriter
    : public clang::RecursiveASTVisitor<MemberCallRewriter> {
public:
  explicit MemberCallRewriter(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }
  bool shouldVisitImplicitCode() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (!ForEachHiddenSpecialization(
            decl, [&](clang::Decl *spec) { return TraverseDecl(spec); })) {
      return false;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitStmt(clang::Stmt *stmt) {
    for (auto &child : stmt->children()) {
      if (auto *call = Rewrite(child)) {
        child = call;
      }
    }
    return true;
  }

  bool VisitVarDecl(clang::VarDecl *var) {
    // Those of the other variables are children of statements.
    if (var->hasGlobalStorage() && var->hasInit()) {
      if (auto *call = Rewrite(var->getInit())) {
        var->setInit(call);
      }
    }
    return true;
  }

  bool VisitFieldDecl(clang::FieldDecl *field) {
    if (field->hasInClassInitializer()) {
      if (auto *call = Rewrite(field->getInClassInitializer())) {
        field->setInClassInitializer(call);
      }
    }
    return true;
  }

  bool VisitCXXConstructorDecl(clang::CXXConstructorDecl *ctor) {
    if (ctor->isDependentContext() ||
        llvm::none_of(ctor->inits(), [&](const auto *init) {
          return Rewrite(init->getInit());
        })) {
      return true;
    }
    auto **inits =
        new (ctx_) clang::CXXCtorInitializer *[ctor->getNumCtorInitializers()];
    llvm::copy(ctor->inits(), inits);
    for (unsigned i = 0; i < ctor->getNumCtorInitializers(); ++i) {
      auto *&init = inits[i];
      if (auto *call = Rewrite(init->getInit());
          call && init->isMemberInitializer()) {
        init = new (ctx_) clang::CXXCtorInitializer(
            ctx_, init->getMember(), init->getMemberLocation(),
            init->getLParenLoc(), call, init->getRParenLoc());
      }
    }
    ctor->setCtorInitializers(inits);
    return true;
  }

private:
  clang::Expr *Rewrite(clang::Stmt *stmt) {
    auto *call = llvm::dyn_cast_or_null<clang::CXXMemberCallExpr>(stmt);
    if (!call || call->isTypeDependent()) {
      return nullptr;
    }
    auto *access = llvm::dyn_cast<clang::BinaryOperator>(
        call->getCallee()->IgnoreParens());
    if (!access || !access->isPtrMemOp()) {
      return nullptr;
    }
    auto *type = access->getRHS()->getType()->getAs<clang::MemberPointerType>();
    auto object = GetMemberFunctionObjectType(ctx_, type);
    auto *member = access->getRHS()->IgnoreParenLValueCasts();
    auto *base = GetObject(access, object.getNonReferenceType());

    // Those of the bases, whose pointers are converted.
    while (auto *cast = GetClassConversion(member)) {
      base = clang::ImplicitCastExpr::Create(
          ctx_,
          ctx_.getQualifiedType(
              ctx_.getCanonicalTagType(cast->getSubExpr()
                                           ->getType()
                                           ->castAs<clang::MemberPointerType>()
                                           ->getMostRecentCXXRecordDecl()),
              object.getNonReferenceType().getLocalQualifiers()),
          clang::CK_DerivedToBase, base, &GetPath(cast), clang::VK_LValue,
          clang::FPOptionsOverride());
      member = cast->getSubExpr()->IgnoreParens();
    }
    if (auto *method = GetNamedMethod(member)) {
      return CallByName(call, base, method);
    }
    if (member != access->getRHS()->IgnoreParenLValueCasts()) {
      base = GetObject(access, object.getNonReferenceType());
    }

    llvm::SmallVector<clang::Expr *> args = {base};
    if (object->isRValueReferenceType()) {
      args[0] = clang::ImplicitCastExpr::Create(
          ctx_, base->getType(), clang::CK_NoOp, base, nullptr,
          clang::VK_XValue, clang::FPOptionsOverride());
    }
    llvm::append_range(args, call->arguments());
    auto *callee = clang::ImplicitCastExpr::Create(
        ctx_, GetMemberFunctionAsPointer(ctx_, type),
        clang::CK_ReinterpretMemberPointer, access->getRHS(), nullptr,
        clang::VK_PRValue, clang::FPOptionsOverride());
    return clang::CallExpr::Create(ctx_, callee, args, call->getType(),
                                   call->getValueKind(), call->getRParenLoc(),
                                   clang::FPOptionsOverride());
  }

  // The object of an access through a pointer to a member, as an lvalue.
  clang::Expr *GetObject(const clang::BinaryOperator *access,
                         clang::QualType type) {
    auto *object = access->getLHS();
    auto *fresh = object->IgnoreParenImpCasts();
    if (access->getOpcode() == clang::BO_PtrMemI) {
      object = clang::UnaryOperator::Create(
          ctx_, object, clang::UO_Deref, object->getType()->getPointeeType(),
          clang::VK_LValue, clang::OK_Ordinary, fresh->getBeginLoc(),
          /*CanOverflow=*/false, clang::FPOptionsOverride());
    } else if (object->isPRValue()) {
      object = new (ctx_) clang::MaterializeTemporaryExpr(
          object->getType(), object, /*BoundToLvalueReference=*/true);
    }
    if (object->isLValue() && ctx_.hasSameType(object->getType(), type)) {
      return object;
    }
    return clang::ImplicitCastExpr::Create(ctx_, type, clang::CK_NoOp, object,
                                           nullptr, clang::VK_LValue,
                                           clang::FPOptionsOverride());
  }

  static clang::CastExpr *GetClassConversion(clang::Expr *expr) {
    auto *cast = llvm::dyn_cast<clang::CastExpr>(expr);
    return cast && cast->getCastKind() == clang::CK_BaseToDerivedMemberPointer
               ? cast
               : nullptr;
  }

  static clang::CXXCastPath &GetPath(clang::CastExpr *cast) {
    static clang::CXXCastPath path;
    path.assign(cast->path_begin(), cast->path_end());
    return path;
  }

  static clang::CXXMethodDecl *GetNamedMethod(clang::Expr *member) {
    while (auto *param =
               llvm::dyn_cast<clang::SubstNonTypeTemplateParmExpr>(member)) {
      member = param->getReplacement()->IgnoreParens();
    }
    auto *address = llvm::dyn_cast<clang::UnaryOperator>(member);
    if (!address || address->getOpcode() != clang::UO_AddrOf) {
      return nullptr;
    }
    auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(
        address->getSubExpr()->IgnoreParens());
    return ref ? llvm::dyn_cast<clang::CXXMethodDecl>(ref->getDecl()) : nullptr;
  }

  clang::Expr *CallByName(clang::CXXMemberCallExpr *call, clang::Expr *object,
                          clang::CXXMethodDecl *method) {
    auto *callee = clang::MemberExpr::CreateImplicit(
        ctx_, object, /*IsArrow=*/false, method, ctx_.BoundMemberTy,
        clang::VK_PRValue, clang::OK_Ordinary);
    llvm::SmallVector<clang::Expr *> args(call->arguments());
    return clang::CXXMemberCallExpr::Create(
        ctx_, callee, args, call->getType(), call->getValueKind(),
        call->getRParenLoc(), clang::FPOptionsOverride());
  }

  clang::ASTContext &ctx_;
};
} // namespace

void RewriteMemberPointerCalls(clang::ASTContext &ctx) {
  if (ctx.getLangOpts().CPlusPlus) {
    MemberCallRewriter(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
  }
}
} // namespace cpp2rust
