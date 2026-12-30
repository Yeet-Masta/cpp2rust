// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/jumps.h"

#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Basic/SourceManager.h>
#include <llvm/ADT/DenseMap.h>
#include <llvm/ADT/DenseSet.h>
#include <llvm/ADT/STLExtras.h>

#include <algorithm>
#include <utility>
#include <vector>

#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
llvm::DenseSet<const clang::Stmt *> flattened_;
llvm::DenseSet<const clang::Stmt *> goto_blocks_;
llvm::DenseSet<const clang::LabelDecl *> targets_;
llvm::DenseSet<std::pair<const clang::LabelDecl *, const clang::Stmt *>>
    in_try_;

// The statements from the body of a function to one in it.
using Path = std::vector<const clang::Stmt *>;

// Whether the labels of the body of the switch are not all at the start of its
// direct children, or there are statements before the first.
bool IsIrregularSwitch(const clang::SwitchStmt *stmt) {
  auto *body = clang::dyn_cast<clang::CompoundStmt>(stmt->getBody());
  if (!body || FindNestedSwitchCase(stmt)) {
    return true;
  }
  if (body->body_empty()) {
    return false;
  }
  const auto *first = body->body_front();
  while (true) {
    if (auto *label = clang::dyn_cast<clang::LabelStmt>(first)) {
      first = label->getSubStmt();
    } else if (auto *attr = clang::dyn_cast<clang::AttributedStmt>(first)) {
      first = attr->getSubStmt();
    } else {
      break;
    }
  }
  return !clang::isa<clang::SwitchCase>(first);
}

class JumpCollector : public clang::RecursiveASTVisitor<JumpCollector> {
public:
  explicit JumpCollector(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (!ForEachHiddenSpecialization(
            decl, [&](clang::Decl *spec) { return TraverseDecl(spec); })) {
      return false;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  // Bodies are visited by Walk.
  bool TraverseStmt(clang::Stmt *) { return true; }

  bool VisitFunctionDecl(clang::FunctionDecl *decl) {
    if (!decl->isDependentContext() && decl->doesThisDeclarationHaveABody() &&
        !ctx_.getSourceManager().isInSystemHeader(decl->getLocation())) {
      Collect(decl->getBody());
    }
    return true;
  }

private:
  void Collect(const clang::Stmt *body) {
    auto outer_path = std::exchange(path_, {});
    auto outer_labels = std::exchange(labels_, decltype(labels_)());
    auto outer_gotos = std::exchange(gotos_, {});
    auto outer_switches = std::exchange(switches_, {});
    auto outer_cases = std::exchange(cases_, decltype(cases_)());
    Walk(body);
    for (const auto &[label, path] : gotos_) {
      AddGoto(label, path);
    }
    // The case labels of a flattened switch are those of blocks.
    for (bool changed = true; std::exchange(changed, false);) {
      for (auto *stmt : switches_) {
        if (flattened_.contains(stmt)) {
          changed |= FlattenCases(stmt);
        }
      }
    }
    path_ = std::move(outer_path);
    labels_ = std::move(outer_labels);
    gotos_ = std::move(outer_gotos);
    switches_ = std::move(outer_switches);
    cases_ = std::move(outer_cases);
  }

  void Walk(const clang::Stmt *stmt) {
    if (!stmt) {
      return;
    }
    path_.push_back(stmt);
    if (auto *label = clang::dyn_cast<clang::LabelStmt>(stmt)) {
      labels_[label->getDecl()] = path_;
      for (size_t i = 0; i + 1 < path_.size(); ++i) {
        if (auto *in = clang::dyn_cast<clang::CXXTryStmt>(path_[i]);
            in && in->getTryBlock() == path_[i + 1]) {
          in_try_.insert({label->getDecl(), in});
        }
      }
    } else if (auto *jump = clang::dyn_cast<clang::GotoStmt>(stmt)) {
      gotos_.emplace_back(jump->getLabel(), path_);
      targets_.insert(jump->getLabel());
    } else if (auto *sc = clang::dyn_cast<clang::SwitchCase>(stmt)) {
      cases_[sc] = path_;
    } else if (auto *decls = clang::dyn_cast<clang::DeclStmt>(stmt)) {
      for (auto *decl : decls->decls()) {
        if (clang::isa<clang::TagDecl>(decl)) {
          TraverseDecl(decl);
        }
      }
    }
    for (const auto *child : stmt->children()) {
      Walk(child);
    }
    if (auto *sw = clang::dyn_cast<clang::SwitchStmt>(stmt)) {
      switches_.push_back(sw);
      if (IsIrregularSwitch(sw)) {
        flattened_.insert(sw);
      }
    }
    path_.pop_back();
  }

  // Flattens the statements around the case labels.
  bool FlattenCases(const clang::SwitchStmt *stmt) {
    bool changed = flattened_.insert(stmt->getBody()).second;
    for (auto *sc = stmt->getSwitchCaseList(); sc;
         sc = sc->getNextSwitchCase()) {
      const auto &path = cases_[sc];
      changed |= Flatten(llvm::ArrayRef(path).drop_front(
          llvm::find(path, stmt) - path.begin()));
    }
    return changed;
  }

  static bool Flatten(llvm::ArrayRef<const clang::Stmt *> path) {
    bool changed = false;
    for (const auto *stmt : path) {
      changed |= flattened_.insert(stmt).second;
    }
    return changed;
  }

  void AddGoto(const clang::LabelDecl *label, const Path &from) {
    auto it = labels_.find(label);
    if (it == labels_.end()) {
      return;
    }
    const auto &to = it->second;
    auto common = std::ranges::mismatch(from, to).in2 - to.begin();
    // The innermost block with both, whose statements can be made blocks.
    auto block = common - 1;
    while (block > 0 && !clang::isa<clang::CompoundStmt>(to[block])) {
      --block;
    }
    if (auto *sw = block > 0 ? clang::dyn_cast<clang::SwitchStmt>(to[block - 1])
                             : nullptr) {
      // The switch macro has the first label of a case.
      const auto *labeled = to[block + 1];
      while (auto *outer = clang::dyn_cast<clang::LabelStmt>(labeled)) {
        labeled = outer->getSubStmt();
      }
      if (to.back() == to[block + 1] &&
          clang::isa<clang::SwitchCase>(labeled)) {
        return;
      }
      flattened_.insert(sw);
    } else {
      goto_blocks_.insert(to[block]);
    }
    Flatten(llvm::ArrayRef(to).drop_front(block + 1));
  }

  clang::ASTContext &ctx_;
  Path path_;
  llvm::DenseMap<const clang::LabelDecl *, Path> labels_;
  std::vector<std::pair<const clang::LabelDecl *, Path>> gotos_;
  std::vector<const clang::SwitchStmt *> switches_;
  llvm::DenseMap<const clang::SwitchCase *, Path> cases_;
};
} // namespace

void CollectJumps(clang::ASTContext &ctx) {
  flattened_.clear();
  goto_blocks_.clear();
  targets_.clear();
  in_try_.clear();
  JumpCollector(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
}

bool IsFlattened(const clang::Stmt *stmt) { return flattened_.contains(stmt); }

bool IsGotoBlock(const clang::Stmt *stmt) {
  return goto_blocks_.contains(stmt);
}

static void AddHoistedVars(clang::Stmt *stmt,
                           std::vector<clang::VarDecl *> &vars) {
  if (!stmt) {
    return;
  }
  if (auto *decls = clang::dyn_cast<clang::DeclStmt>(stmt)) {
    for (auto *decl : decls->decls()) {
      if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
          var && var->isLocalVarDecl() && !IsGlobalVar(var)) {
        vars.push_back(var);
      }
    }
    return;
  }
  if (clang::isa<clang::LabelStmt, clang::SwitchCase>(stmt) ||
      IsFlattened(stmt)) {
    for (auto *child : stmt->children()) {
      AddHoistedVars(child, vars);
    }
  }
}

std::vector<clang::VarDecl *> GetHoistedVars(clang::Stmt *stmt) {
  std::vector<clang::VarDecl *> vars;
  if (auto *body = clang::dyn_cast<clang::CompoundStmt>(stmt)) {
    for (auto *child : body->body()) {
      AddHoistedVars(child, vars);
    }
  } else {
    AddHoistedVars(stmt, vars);
  }
  return vars;
}

bool IsJumpTarget(const clang::LabelDecl *label) {
  return targets_.contains(label);
}

bool IsInTryBlock(const clang::LabelDecl *label,
                  const clang::CXXTryStmt *stmt) {
  return in_try_.contains({label, stmt});
}
} // namespace cpp2rust
