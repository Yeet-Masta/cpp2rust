// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/compound_literals.h"

#include <clang/AST/Expr.h>
#include <clang/AST/RecursiveASTVisitor.h>

#include <format>
#include <vector>

namespace cpp2rust {
namespace {
class LiteralVisitor : public clang::RecursiveASTVisitor<LiteralVisitor> {
public:
  explicit LiteralVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  // Those of the inner literals are replaced first.
  bool shouldTraversePostOrder() const { return true; }

  void Run() {
    auto *unit = ctx_.getTranslationUnitDecl();
    TraverseDecl(unit);
    for (auto *var : globals_) {
      unit->addDecl(var);
    }
  }

  bool TraverseFunctionDecl(clang::FunctionDecl *function) {
    if (!function->doesThisDeclarationHaveABody()) {
      return true;
    }
    function_ = function;
    locals_.clear();
    RecursiveASTVisitor::TraverseFunctionDecl(function);
    if (!locals_.empty()) {
      auto *body = function->getBody();
      auto loc = body->getBeginLoc();
      std::vector<clang::Stmt *> stmts;
      for (auto *var : locals_) {
        stmts.push_back(
            new (ctx_) clang::DeclStmt(clang::DeclGroupRef(var), loc, loc));
      }
      for (auto *stmt : body->children()) {
        stmts.push_back(stmt);
      }
      function->setBody(clang::CompoundStmt::Create(
          ctx_, stmts, clang::FPOptionsOverride(), loc, body->getEndLoc()));
    }
    function_ = nullptr;
    return true;
  }

  // Their operands aren't evaluated.
  bool TraverseUnaryExprOrTypeTraitExpr(clang::UnaryExprOrTypeTraitExpr *) {
    return true;
  }

  bool VisitVarDecl(clang::VarDecl *var) {
    if (var->hasInit()) {
      if (auto *literal = GetObject(var->getInit())) {
        var->setInit(Replace(literal));
      }
    }
    return true;
  }

  bool VisitStmt(clang::Stmt *stmt) {
    auto *cast = llvm::dyn_cast<clang::ImplicitCastExpr>(stmt);
    if (cast && cast->getCastKind() == clang::CK_LValueToRValue) {
      return true;
    }
    for (auto &child : stmt->children()) {
      if (auto *literal = GetObject(child)) {
        child = Replace(literal);
      }
    }
    return true;
  }

private:
  static clang::CompoundLiteralExpr *GetObject(clang::Stmt *stmt) {
    auto *literal = llvm::dyn_cast_or_null<clang::CompoundLiteralExpr>(stmt);
    return literal && literal->isLValue() ? literal : nullptr;
  }

  clang::Expr *Replace(clang::CompoundLiteralExpr *literal) {
    auto loc = literal->getBeginLoc();
    auto type = literal->getType();
    bool is_global = literal->isFileScope() || !function_;
    auto *context =
        is_global
            ? static_cast<clang::DeclContext *>(ctx_.getTranslationUnitDecl())
            : function_;
    auto *var = clang::VarDecl::Create(
        ctx_, context, loc, loc,
        &ctx_.Idents.get(std::format("__literal{}", count_++)),
        ctx_.getUnqualifiedArrayType(type),
        ctx_.getTrivialTypeSourceInfo(type, loc),
        is_global ? clang::SC_Static : clang::SC_None);
    var->setReferenced();
    var->markUsed(ctx_);
    auto make_ref = [&](clang::QualType ref_type) {
      return clang::DeclRefExpr::Create(
          ctx_, clang::NestedNameSpecifierLoc(), clang::SourceLocation(), var,
          /*RefersToEnclosingVariableOrCapture=*/false, loc, ref_type,
          clang::VK_LValue);
    };
    if (is_global) {
      var->setInit(literal->getInitializer());
      globals_.push_back(var);
      return make_ref(type);
    }

    // Each evaluation initializes the object again: *(var = init, &var).
    locals_.push_back(var);
    auto pointer = ctx_.getPointerType(type);
    auto *assign = clang::BinaryOperator::Create(
        ctx_, make_ref(ctx_.getUnqualifiedArrayType(type)),
        literal->getInitializer(), clang::BO_Assign,
        ctx_.getUnqualifiedArrayType(type), clang::VK_PRValue,
        clang::OK_Ordinary, loc, clang::FPOptionsOverride());
    auto *address = clang::UnaryOperator::Create(
        ctx_, make_ref(type), clang::UO_AddrOf, pointer, clang::VK_PRValue,
        clang::OK_Ordinary, loc, /*CanOverflow=*/false,
        clang::FPOptionsOverride());
    auto *comma = clang::BinaryOperator::Create(
        ctx_, assign, address, clang::BO_Comma, pointer, clang::VK_PRValue,
        clang::OK_Ordinary, loc, clang::FPOptionsOverride());
    auto *paren = new (ctx_) clang::ParenExpr(loc, loc, comma);
    auto *object = clang::UnaryOperator::Create(
        ctx_, paren, clang::UO_Deref, type, clang::VK_LValue,
        clang::OK_Ordinary, loc, /*CanOverflow=*/false,
        clang::FPOptionsOverride());
    return new (ctx_) clang::ParenExpr(loc, loc, object);
  }

  clang::ASTContext &ctx_;
  clang::FunctionDecl *function_ = nullptr;
  std::vector<clang::VarDecl *> locals_;
  std::vector<clang::VarDecl *> globals_;
  unsigned count_ = 0;
};
} // namespace

void NameCompoundLiterals(clang::ASTContext &ctx) {
  if (!ctx.getLangOpts().CPlusPlus) {
    LiteralVisitor(ctx).Run();
  }
}
} // namespace cpp2rust
