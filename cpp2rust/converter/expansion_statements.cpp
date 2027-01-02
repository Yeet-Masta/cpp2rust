// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/expansion_statements.h"

#include <clang/AST/DeclTemplate.h>
#include <clang/AST/StmtCXX.h>

#include "converter/expr_replacer.h"

namespace cpp2rust {
namespace {
// Whether the statement leaves, or continues, the loop that it is in.
bool JumpsInLoop(const clang::Stmt *stmt, bool in_switch = false) {
  if (!stmt || clang::isa<clang::Expr, clang::ForStmt, clang::WhileStmt,
                          clang::DoStmt, clang::CXXForRangeStmt>(stmt)) {
    return false;
  }
  if (clang::isa<clang::ContinueStmt>(stmt) ||
      (clang::isa<clang::BreakStmt>(stmt) && !in_switch)) {
    return true;
  }
  in_switch |= clang::isa<clang::SwitchStmt>(stmt);
  return llvm::any_of(stmt->children(), [&](const clang::Stmt *child) {
    return JumpsInLoop(child, in_switch);
  });
}

// Moves the variables of an expansion statement to the function.
class VariableMover : public ProgramVisitor<VariableMover> {
public:
  bool VisitDecl(clang::Decl *decl) {
    auto *lexical = Enclosing(decl->getLexicalDeclContext());
    if (auto *context = Enclosing(decl->getDeclContext())) {
      decl->setDeclContext(context);
    }
    if (lexical) {
      decl->setLexicalDeclContext(lexical);
    }
    return true;
  }

private:
  static clang::DeclContext *Enclosing(clang::DeclContext *context) {
    if (!clang::isa_and_nonnull<clang::CXXExpansionStmtDecl>(context)) {
      return nullptr;
    }
    while (clang::isa<clang::CXXExpansionStmtDecl>(context)) {
      context = context->getParent();
    }
    return context;
  }
};

class StatementReplacer : public ExprReplacer<StatementReplacer> {
public:
  explicit StatementReplacer(clang::ASTContext &ctx) : ctx_(ctx) {}

  clang::Stmt *Replace(clang::Stmt *stmt) {
    auto *decl_stmt = clang::dyn_cast<clang::DeclStmt>(stmt);
    if (!decl_stmt || !decl_stmt->isSingleDecl()) {
      return stmt;
    }
    auto *decl = clang::dyn_cast<clang::CXXExpansionStmtDecl>(
        decl_stmt->getSingleDecl());
    auto *expansion = decl ? decl->getInstantiations() : nullptr;
    if (!expansion) {
      return stmt;
    }
    auto loc = stmt->getBeginLoc();
    llvm::SmallVector<clang::Stmt *> stmts(expansion->getPreambleStmts());
    auto instances = expansion->getInstantiations();
    if (llvm::any_of(instances, [](const clang::Stmt *instance) {
          return JumpsInLoop(instance);
        })) {
      stmts.push_back(CreateLoop(decl, instances, loc));
    } else {
      llvm::append_range(stmts, instances);
    }
    auto *block = clang::CompoundStmt::Create(
        ctx_, stmts, clang::FPOptionsOverride(), loc, stmt->getEndLoc());
    VariableMover().TraverseStmt(block);
    return block;
  }

private:
  // A loop whose iterations each run the next instance, so that a break and a
  // continue do what they do in the expansion statement.
  clang::Stmt *CreateLoop(clang::CXXExpansionStmtDecl *decl,
                          llvm::ArrayRef<clang::Stmt *> instances,
                          clang::SourceLocation loc) {
    auto type = ctx_.IntTy;
    auto literal = [&](unsigned value) {
      return clang::IntegerLiteral::Create(
          ctx_, llvm::APInt(ctx_.getIntWidth(type), value), type, loc);
    };
    auto *index = clang::VarDecl::Create(
        ctx_, decl, loc, loc, &ctx_.Idents.get("__instance"), type,
        ctx_.getTrivialTypeSourceInfo(type, loc), clang::SC_None);
    index->setInit(literal(0));
    index->markUsed(ctx_);
    auto read = [&]() -> clang::Expr * {
      auto *ref = clang::DeclRefExpr::Create(
          ctx_, {}, {}, index, /*RefersToEnclosingVariableOrCapture=*/false,
          loc, type, clang::VK_LValue);
      return clang::ImplicitCastExpr::Create(
          ctx_, type, clang::CK_LValueToRValue, ref, nullptr, clang::VK_PRValue,
          clang::FPOptionsOverride());
    };
    auto compare = [&](clang::BinaryOperatorKind kind, unsigned value) {
      return clang::BinaryOperator::Create(
          ctx_, read(), literal(value), kind, ctx_.BoolTy, clang::VK_PRValue,
          clang::OK_Ordinary, loc, clang::FPOptionsOverride());
    };
    clang::Stmt *body = nullptr;
    for (unsigned i = instances.size(); i-- > 0;) {
      body = clang::IfStmt::Create(ctx_, loc, clang::IfStatementKind::Ordinary,
                                   nullptr, nullptr, compare(clang::BO_EQ, i),
                                   loc, loc, instances[i], loc, body);
    }
    auto *increment = clang::UnaryOperator::Create(
        ctx_,
        clang::DeclRefExpr::Create(ctx_, {}, {}, index, false, loc, type,
                                   clang::VK_LValue),
        clang::UO_PreInc, type, clang::VK_LValue, clang::OK_Ordinary, loc,
        /*CanOverflow=*/false, clang::FPOptionsOverride());
    auto *init =
        new (ctx_) clang::DeclStmt(clang::DeclGroupRef(index), loc, loc);
    return new (ctx_)
        clang::ForStmt(ctx_, init, compare(clang::BO_LT, instances.size()),
                       nullptr, increment, body, loc, loc, loc);
  }

  clang::ASTContext &ctx_;
};
} // namespace

void UnrollExpansionStatements(clang::ASTContext &ctx) {
  if (ctx.getLangOpts().CPlusPlus26) {
    StatementReplacer(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
  }
}
} // namespace cpp2rust
