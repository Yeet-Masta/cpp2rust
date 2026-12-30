// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/call_chains.h"

#include <clang/AST/ExprCXX.h>
#include <clang/AST/StmtCXX.h>
#include <llvm/ADT/DenseMap.h>

#include <format>
#include <functional>
#include <vector>

#include "converter/converter_lib.h"
#include "converter/mapper.h"

namespace cpp2rust {
namespace {
// The calls of a chain without a translation rule that nest in one statement.
constexpr unsigned kMaxDepth = 3;
// The shortest chain that is split.
constexpr unsigned kMinLength = 5;

struct Link {
  clang::Expr *call;
  // Replaces the call where the next one uses it.
  std::function<void(clang::Expr *)> replace;
};

// Whether the end of the statement destroys a temporary of the expression that
// the user can tell from one destroyed earlier.
bool HasTemporary(const clang::Stmt *stmt, bool any) {
  if (!stmt || clang::isa<clang::LambdaExpr>(stmt)) {
    return false;
  }
  if (auto *temporary = clang::dyn_cast<clang::CXXBindTemporaryExpr>(stmt)) {
    auto *record = temporary->getType()->getAsCXXRecordDecl();
    if (any || !record || IsUserDefinedDecl(record)) {
      return true;
    }
  }
  if (any && clang::isa<clang::MaterializeTemporaryExpr>(stmt)) {
    return true;
  }
  return llvm::any_of(stmt->children(), [&](const clang::Stmt *child) {
    return HasTemporary(child, any);
  });
}

// The calls from the last to the first, or none if they can't be split.
std::vector<Link> GetLinks(clang::Expr *expr) {
  std::vector<Link> links;
  std::function<void(clang::Expr *)> replace;
  while (true) {
    if (auto *paren = clang::dyn_cast<clang::ParenExpr>(expr)) {
      replace = [paren](clang::Expr *e) { paren->setSubExpr(e); };
      expr = paren->getSubExpr();
      continue;
    }
    if (auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(expr);
        cast && cast->isLValue()) {
      replace = [cast](clang::Expr *e) { cast->setSubExpr(e); };
      expr = cast->getSubExpr();
      continue;
    }
    auto *call = clang::dyn_cast<clang::CallExpr>(expr);
    if (!call || (!links.empty() && !call->isLValue())) {
      break;
    }
    Link link{call, std::move(replace)};
    unsigned first_arg = 0;
    if (clang::isa<clang::CXXOperatorCallExpr>(call) && call->getNumArgs()) {
      first_arg = 1;
      replace = [call](clang::Expr *e) { call->setArg(0, e); };
      expr = call->getArg(0);
    } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(
                   call->getCallee()->IgnoreParens());
               member && clang::isa<clang::CXXMemberCallExpr>(call) &&
               !member->isArrow()) {
      replace = [member](clang::Expr *e) { member->setBase(e); };
      expr = member->getBase();
    } else {
      break;
    }
    if (llvm::any_of(llvm::drop_begin(call->arguments(), first_arg),
                     [](auto *arg) { return HasTemporary(arg, false); })) {
      return {};
    }
    links.push_back(std::move(link));
  }
  if (HasTemporary(expr, true)) {
    return {};
  }
  return links;
}
} // namespace

clang::Stmt *SplitCallChain(clang::ASTContext &ctx,
                            clang::FunctionDecl *function, clang::Stmt *stmt) {
  static llvm::DenseMap<const clang::Stmt *, clang::Stmt *> split;
  if (auto it = split.find(stmt); it != split.end()) {
    return it->second;
  }
  auto *returned = clang::dyn_cast_or_null<clang::ReturnStmt>(stmt);
  auto *expr = returned ? returned->getRetValue()
                        : clang::dyn_cast_or_null<clang::Expr>(stmt);
  if (!expr) {
    return stmt;
  }
  auto *cleanups = clang::dyn_cast<clang::ExprWithCleanups>(expr);
  auto links = GetLinks(cleanups ? cleanups->getSubExpr() : expr);
  if (links.size() < kMinLength) {
    return stmt;
  }
  std::vector<unsigned> nested;
  for (unsigned i = links.size(); i-- > 0;) {
    if (!Mapper::Contains(ctx, links[i].call)) {
      nested.push_back(i);
    }
  }
  if (nested.size() < kMinLength) {
    return stmt;
  }

  std::vector<clang::Stmt *> stmts;
  for (unsigned i = kMaxDepth - 1; i + 1 < nested.size(); i += kMaxDepth) {
    auto &link = links[nested[i]];
    auto type = link.call->getType();
    auto loc = link.call->getBeginLoc();
    auto ref_type = ctx.getLValueReferenceType(type);
    auto *var = clang::VarDecl::Create(
        ctx, function, loc, loc,
        &ctx.Idents.get(std::format("__chain{}", stmts.size())), ref_type,
        ctx.getTrivialTypeSourceInfo(ref_type, loc), clang::SC_None);
    var->setReferenced();
    var->markUsed(ctx);
    clang::Expr *init = link.call;
    if (cleanups) {
      init = clang::ExprWithCleanups::Create(
          ctx, init, cleanups->cleanupsHaveSideEffects(), {});
    }
    var->setInit(init);
    stmts.push_back(new (ctx)
                        clang::DeclStmt(clang::DeclGroupRef(var), loc, loc));
    link.replace(clang::DeclRefExpr::Create(
        ctx, clang::NestedNameSpecifierLoc(), clang::SourceLocation(), var,
        /*RefersToEnclosingVariableOrCapture=*/false, loc, type,
        clang::VK_LValue));
  }
  stmts.push_back(stmt);
  auto *block =
      clang::CompoundStmt::Create(ctx, stmts, clang::FPOptionsOverride(),
                                  stmt->getBeginLoc(), stmt->getEndLoc());
  split[stmt] = block;
  return block;
}
} // namespace cpp2rust
