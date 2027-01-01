// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/mapper.h"

#include <clang/AST/ExprCXX.h>
#include <llvm/ADT/StringSet.h>

#include <cstdlib>
#include <format>
#include <optional>
#include <utility>
#include <vector>

#include "converter/allocation.h"
#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/rules/matcher.h"
#include "converter/rules/registry.h"
#include "converter/translation_rule.h"

namespace cpp2rust::Mapper {

bool Contains(clang::ASTContext &ctx, clang::QualType qual_type) {
  return RuleRegistry::Search(ctx, qual_type).first != nullptr;
}

bool Contains(clang::ASTContext &ctx, const clang::Expr *expr) {
  return RuleRegistry::Search(ctx, expr).first != nullptr;
}

bool IsRefExpr(clang::ASTContext &ctx, const clang::Expr *expr) {
  const auto *rule = RuleRegistry::GetExprRule(ctx, expr);
  return rule && rule->refExprOperand();
}

bool HasFunctionOfRuntime(const clang::FunctionDecl *decl) {
  static const llvm::StringSet<> names = {
      "calloc", "fcntl",  "fread", "free",   "fwrite",  "ioctl",
      "malloc", "mremap", "open",  "openat", "realloc", "strdup"};
  return !IsUserDefinedDecl(decl) && decl->getIdentifier() &&
         names.contains(decl->getName());
}

std::string MapFunctionName(clang::ASTContext &ctx,
                            const clang::FunctionDecl *decl) {
  assert(decl);
  // The function of libcc2rs that a pointer to a library function points to,
  // which both models name alike.
  if (HasFunctionOfRuntime(decl)) {
    return std::format("c_{}", decl->getNameAsString());
  }
  if (decl->isReplaceableGlobalAllocationFunction()) {
    decl = ResolveAllocationFunction(const_cast<clang::FunctionDecl *>(decl));
    if (!IsReplacedAllocationFunction(decl) && decl->getNumParams() == 1) {
      auto op = decl->getOverloadedOperator();
      return op == clang::OO_New || op == clang::OO_Array_New ? "c_malloc"
                                                              : "c_free";
    }
  }
  return GetNamedDeclAsString(decl->getCanonicalDecl());
}

std::string Map(clang::ASTContext &ctx, clang::QualType qual_type) {
  auto rule = RuleRegistry::Search(ctx, qual_type).first;
  return rule ? rule->type_info.type : std::string();
}

std::string Map(Converter &converter, clang::QualType qual_type) {
  auto [rule, subs] =
      RuleRegistry::Search(converter.GetASTContext(), qual_type);
  if (!rule) {
    return {};
  }
  const auto *type = &rule->type_info.type;
  if (!rule->defaulted.empty()) {
    auto defaulted = RuleRegistry::GetDefaultedGenerics(
        converter.GetASTContext(), qual_type);
    for (const auto &without : rule->defaulted) {
      if (!llvm::all_of(without.generics, [&](unsigned n) {
            return llvm::is_contained(defaulted, n);
          })) {
        break;
      }
      type = &without.type;
    }
  }
  return Matcher::InstantiateTgt(converter, subs, *type);
}

std::optional<TranslationRule::Elems> Elems(Converter &converter,
                                            clang::QualType qual_type) {
  auto [rule, subs] =
      RuleRegistry::Search(converter.GetASTContext(), qual_type);
  if (!rule || !rule->type_info.elems) {
    return std::nullopt;
  }
  auto &elems = *rule->type_info.elems;
  return TranslationRule::Elems{
      elems.kind, Matcher::InstantiateTgt(converter, subs, elems.type)};
}

std::string MapInitializer(Converter &converter, clang::QualType qual_type) {
  auto [rule, subs] =
      RuleRegistry::Search(converter.GetASTContext(), qual_type);
  if (rule && !rule->initializer.empty()) {
    return converter.ConvertIRFragment(rule->initializer, subs, nullptr, {},
                                       nullptr);
  }
  return {};
}

std::string GetParamType(Converter &converter, const clang::Expr *expr,
                         unsigned index) {
  auto [rule, subs] = RuleRegistry::Search(converter.GetASTContext(), expr);
  return Matcher::InstantiateTgt(converter, subs, rule->params.at(index).type);
}

} // namespace cpp2rust::Mapper
