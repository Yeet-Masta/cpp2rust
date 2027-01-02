// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/constant_objects.h"

#include <clang/AST/Expr.h>
#include <clang/AST/ExprCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>

#include "converter/converter_lib.h"
#include "converter/template_objects.h"

namespace cpp2rust {
namespace {
// The classes of the library aren't made of the members that values have.
bool HasOnlyProgramClasses(clang::ASTContext &ctx, clang::QualType type) {
  type = ctx.getBaseElementType(type);
  auto *record = type->getAsCXXRecordDecl();
  if (!record) {
    return !type->isReferenceType();
  }
  return IsUserDefinedDecl(record) && !record->isInStdNamespace() &&
         !record->isLambda() && !record->isDynamicClass() &&
         llvm::all_of(record->bases(),
                      [&](const auto &base) {
                        return HasOnlyProgramClasses(ctx, base.getType());
                      }) &&
         llvm::all_of(record->fields(), [&](const auto *field) {
           return HasOnlyProgramClasses(ctx, field->getType());
         });
}

class ConstantVisitor : public clang::RecursiveASTVisitor<ConstantVisitor> {
public:
  explicit ConstantVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool VisitVarDecl(clang::VarDecl *var) {
    auto type = var->getType();
    if (!var->hasInit() || type->isDependentType() ||
        var->getInit()->isValueDependent() ||
        clang::isa<clang::ParmVarDecl>(var) ||
        !HasConstantEvaluatedInit(ctx_, var) ||
        !IsObjectOfProgram(type, var->getInit())) {
      return true;
    }
    auto *value = var->evaluateValue();
    auto *init = value ? MakeConstantExpr(ctx_, var->getLocation(), *value,
                                          type.getUnqualifiedType())
                       : nullptr;
    if (init) {
      bool is_constant = var->hasConstantInitialization();
      var->setInit(init);
      var->ensureEvaluatedStmt()->HasConstantInitialization = is_constant;
    }
    return true;
  }

  bool VisitConstantExpr(clang::ConstantExpr *expr) {
    if (!expr->hasAPValueResult() || expr->isValueDependent() ||
        !IsObjectOfProgram(expr->getType(), expr->getSubExpr())) {
      return true;
    }
    if (auto *value =
            MakeConstantExpr(ctx_, expr->getExprLoc(), expr->getAPValueResult(),
                             expr->getType().getUnqualifiedType())) {
      expr->setSubExpr(value);
    }
    return true;
  }

private:
  bool IsObjectOfProgram(clang::QualType type, const clang::Expr *init) {
    return ctx_.getBaseElementType(type)->isRecordType() &&
           HasOnlyProgramClasses(ctx_, type) && QueriesConstantEvaluation(init);
  }

  clang::ASTContext &ctx_;
};
} // namespace

void EvaluateConstantObjects(clang::ASTContext &ctx) {
  if (ctx.getLangOpts().CPlusPlus11) {
    ConstantVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
  }
}
} // namespace cpp2rust
