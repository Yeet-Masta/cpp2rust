// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/complex_numbers.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <llvm/ADT/DenseMap.h>

namespace cpp2rust {
namespace {
class PartVisitor : public clang::RecursiveASTVisitor<PartVisitor> {
public:
  explicit PartVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldTraversePostOrder() const { return true; }

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool VisitStmt(clang::Stmt *stmt) {
    for (auto &child : stmt->children()) {
      child = Replace(child);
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
    if (var->hasInit()) {
      if (auto *init = var->getInit(); init && Replace(init) != init) {
        var->setInit(llvm::cast<clang::Expr>(Replace(init)));
      }
    }
    return true;
  }

private:
  clang::Stmt *Replace(clang::Stmt *stmt) {
    auto *part = llvm::dyn_cast_or_null<clang::UnaryOperator>(stmt);
    if (!part || part->isTypeDependent() ||
        (part->getOpcode() != clang::UO_Real &&
         part->getOpcode() != clang::UO_Imag)) {
      return stmt;
    }
    bool is_real = part->getOpcode() == clang::UO_Real;
    auto *number = part->getSubExpr();
    auto loc = part->getBeginLoc();
    if (auto *complex = number->getType()->getAs<clang::ComplexType>()) {
      auto *base =
          new (ctx_) clang::ParenExpr(loc, number->getEndLoc(), number);
      return clang::MemberExpr::CreateImplicit(
          ctx_, base, /*IsArrow=*/false,
          GetField(complex->getElementType(), is_real, loc), part->getType(),
          part->getValueKind(), clang::OK_Ordinary);
    }
    if (is_real) {
      return number;
    }
    auto type = part->getType();
    clang::Expr *zero =
        type->isFloatingType()
            ? static_cast<clang::Expr *>(clang::FloatingLiteral::Create(
                  ctx_,
                  llvm::APFloat::getZero(ctx_.getFloatTypeSemantics(type)),
                  /*isexact=*/true, type, loc))
            : clang::IntegerLiteral::Create(
                  ctx_, llvm::APInt(ctx_.getIntWidth(type), 0), type, loc);
    if (!number->HasSideEffects(ctx_)) {
      return zero;
    }
    auto *comma = clang::BinaryOperator::Create(
        ctx_, number, zero, clang::BO_Comma, type, clang::VK_PRValue,
        clang::OK_Ordinary, loc, clang::FPOptionsOverride());
    return new (ctx_) clang::ParenExpr(loc, loc, comma);
  }

  clang::FieldDecl *GetField(clang::QualType type, bool is_real,
                             clang::SourceLocation loc) {
    auto &fields = fields_[type.getCanonicalType().getAsOpaquePtr()];
    if (!fields.first) {
      auto *unit = ctx_.getTranslationUnitDecl();
      auto *name = &ctx_.Idents.get("Complex");
      auto kind = clang::TagTypeKind::Struct;
      clang::RecordDecl *record =
          ctx_.getLangOpts().CPlusPlus
              ? clang::CXXRecordDecl::Create(ctx_, kind, unit, loc, loc, name)
              : clang::RecordDecl::Create(ctx_, kind, unit, loc, loc, name);
      record->startDefinition();
      auto add = [&](const char *part) {
        auto *field = clang::FieldDecl::Create(
            ctx_, record, loc, loc, &ctx_.Idents.get(part), type,
            ctx_.getTrivialTypeSourceInfo(type, loc), /*BW=*/nullptr,
            /*Mutable=*/false, clang::ICIS_NoInit);
        field->setAccess(clang::AS_public);
        record->addDecl(field);
        return field;
      };
      fields.first = add("re");
      fields.second = add("im");
      record->completeDefinition();
    }
    return is_real ? fields.first : fields.second;
  }

  clang::ASTContext &ctx_;
  llvm::DenseMap<void *, std::pair<clang::FieldDecl *, clang::FieldDecl *>>
      fields_;
};
} // namespace

void NameComplexParts(clang::ASTContext &ctx) {
  PartVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
}

bool IsComplexCast(const clang::CastExpr *expr) {
  return expr->getCastKind() != clang::CK_LValueToRValue &&
         expr->getCastKind() != clang::CK_NoOp &&
         expr->getCastKind() != clang::CK_ToVoid &&
         (expr->getType()->isAnyComplexType() ||
          expr->getSubExpr()->getType()->isAnyComplexType());
}
} // namespace cpp2rust
