// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/computed_gotos.h"

#include <clang/AST/Expr.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <llvm/ADT/MapVector.h>

namespace cpp2rust {
namespace {
// Replaces the addresses in the function, whose labels get the numbers from 1.
class AddressReplacer : public clang::RecursiveASTVisitor<AddressReplacer> {
public:
  explicit AddressReplacer(clang::ASTContext &ctx) : ctx_(ctx) {}

  // The operands of the statements that Replace makes have been replaced.
  bool shouldTraversePostOrder() const { return true; }

  bool shouldVisitTemplateInstantiations() const { return true; }

  // The functions in this one have their own labels.
  bool TraverseLambdaExpr(clang::LambdaExpr *) { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    return llvm::isa_and_nonnull<clang::FunctionDecl, clang::RecordDecl>(
               decl) ||
           RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitStmt(clang::Stmt *stmt) {
    for (auto &child : stmt->children()) {
      if (auto *address = llvm::dyn_cast_or_null<clang::AddrLabelExpr>(child)) {
        child = GetNumber(address);
      } else if (llvm::isa_and_nonnull<clang::IndirectGotoStmt>(child)) {
        jumps_.push_back(&child);
      }
    }
    return true;
  }

  // The semantic form of a list has its own references to the elements.
  bool VisitInitListExpr(clang::InitListExpr *list) {
    for (auto *form : {list->getSemanticForm(), list->getSyntacticForm()}) {
      if (form && form != list) {
        VisitStmt(form);
      }
    }
    return true;
  }

  bool VisitVarDecl(clang::VarDecl *var) {
    if (auto *address = llvm::dyn_cast_or_null<clang::AddrLabelExpr>(
            var->hasInit() ? var->getInit() : nullptr)) {
      var->setInit(GetNumber(address));
    }
    return true;
  }

  // Once all the labels are known.
  void ReplaceJumps() {
    for (auto *jump : jumps_) {
      *jump = GetSwitch(llvm::cast<clang::IndirectGotoStmt>(*jump));
    }
  }

private:
  clang::Expr *GetLiteral(uint64_t number, clang::SourceLocation loc) {
    auto type = ctx_.getUIntPtrType();
    return clang::IntegerLiteral::Create(
        ctx_, llvm::APInt(ctx_.getIntWidth(type), number), type, loc);
  }

  clang::Expr *GetNumber(clang::AddrLabelExpr *address) {
    auto [it, _] =
        numbers_.try_emplace(address->getLabel(), numbers_.size() + 1);
    auto loc = address->getBeginLoc();
    auto type = address->getType();
    return clang::CStyleCastExpr::Create(
        ctx_, type, clang::VK_PRValue, clang::CK_IntegralToPointer,
        GetLiteral(it->second, loc), nullptr, clang::FPOptionsOverride(),
        ctx_.getTrivialTypeSourceInfo(type, loc), loc, loc);
  }

  clang::Stmt *GetSwitch(clang::IndirectGotoStmt *jump) {
    auto loc = jump->getBeginLoc();
    auto type = ctx_.getUIntPtrType();
    auto *number = clang::CStyleCastExpr::Create(
        ctx_, type, clang::VK_PRValue, clang::CK_PointerToIntegral,
        jump->getTarget(), nullptr, clang::FPOptionsOverride(),
        ctx_.getTrivialTypeSourceInfo(type, loc), loc, loc);
    auto *result =
        clang::SwitchStmt::Create(ctx_, nullptr, nullptr, number, loc, loc);
    result->setSwitchLoc(loc);
    std::vector<clang::Stmt *> cases;
    for (auto [label, value] : numbers_) {
      auto *literal = clang::ConstantExpr::Create(
          ctx_, GetLiteral(value, loc),
          clang::APValue(ctx_.MakeIntValue(value, type)));
      auto *next =
          clang::CaseStmt::Create(ctx_, literal, nullptr, loc, loc, loc);
      next->setSubStmt(new (ctx_) clang::GotoStmt(label, loc, loc));
      result->addSwitchCase(next);
      cases.push_back(next);
    }
    result->setBody(clang::CompoundStmt::Create(
                        ctx_, cases, clang::FPOptionsOverride(), loc, loc),
                    loc);
    return result;
  }

  clang::ASTContext &ctx_;
  llvm::MapVector<clang::LabelDecl *, uint64_t> numbers_;
  std::vector<clang::Stmt **> jumps_;
};

class FunctionVisitor : public clang::RecursiveASTVisitor<FunctionVisitor> {
public:
  explicit FunctionVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool VisitFunctionDecl(clang::FunctionDecl *function) {
    if (function->doesThisDeclarationHaveABody()) {
      AddressReplacer replacer(ctx_);
      replacer.TraverseStmt(function->getBody());
      replacer.ReplaceJumps();
    }
    return true;
  }

private:
  clang::ASTContext &ctx_;
};
} // namespace

void ReplaceComputedGotos(clang::ASTContext &ctx) {
  FunctionVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
}
} // namespace cpp2rust
