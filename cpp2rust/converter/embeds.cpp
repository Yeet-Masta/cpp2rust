// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/embeds.h"

#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
// Has the conversions of `init` for the literal in place of its #embed.
clang::Expr *ConvertAs(clang::ASTContext &ctx, const clang::Expr *init,
                       clang::Expr *literal) {
  auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(init);
  return cast ? clang::ImplicitCastExpr::Create(
                    ctx, cast->getType(), cast->getCastKind(),
                    ConvertAs(ctx, cast->getSubExpr(), literal), nullptr,
                    cast->getValueKind(), cast->getFPFeatures())
              : literal;
}

class EmbedExpander : public ProgramVisitor<EmbedExpander> {
public:
  explicit EmbedExpander(clang::ASTContext &ctx) : ctx_(ctx) {}

  // The list whose elements are converted to those of the object is implicit.
  bool shouldVisitImplicitCode() const { return true; }

  bool VisitInitListExpr(clang::InitListExpr *expr) {
    auto is_embed = [](const clang::Expr *init) {
      return init && clang::isa<clang::EmbedExpr>(init->IgnoreImpCasts());
    };
    if (llvm::none_of(expr->inits(), is_embed)) {
      return true;
    }
    std::vector<clang::Expr *> inits;
    for (auto *init : expr->inits()) {
      if (!is_embed(init)) {
        inits.push_back(init);
        continue;
      }
      auto *embed = clang::cast<clang::EmbedExpr>(init->IgnoreImpCasts());
      for (const auto *byte : embed->underlying_data_elements()) {
        inits.push_back(ConvertAs(ctx_, init,
                                  clang::IntegerLiteral::Create(
                                      ctx_, byte->getValue(), byte->getType(),
                                      embed->getBeginLoc())));
      }
    }
    expr->resizeInits(ctx_, inits.size());
    for (size_t i = 0; i < inits.size(); ++i) {
      expr->setInit(i, inits[i]);
    }
    return true;
  }

private:
  clang::ASTContext &ctx_;
};
} // namespace

void ExpandEmbeds(clang::ASTContext &ctx) {
  EmbedExpander(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
}
} // namespace cpp2rust
