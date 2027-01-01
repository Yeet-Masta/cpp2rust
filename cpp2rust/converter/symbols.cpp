// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/symbols.h"

#include <clang/AST/Expr.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Basic/TargetInfo.h>
#include <llvm/ADT/StringMap.h>
#include <llvm/ADT/StringSet.h>

#include <algorithm>
#include <cctype>
#include <memory>
#include <vector>

#include "converter/converter_lib.h"
#include "converter/mapper.h"

namespace cpp2rust {
namespace {
struct Definition {
  Symbol symbol;
  bool is_weak = false;
};

// By the name of the linker.
llvm::StringMap<Definition> definitions;
llvm::StringMap<Definition> aliases;

bool IsWeak(const clang::Decl *decl) {
  return llvm::any_of(decl->redecls(), [](const clang::Decl *redecl) {
    return redecl->hasAttr<clang::WeakAttr>() ||
           redecl->hasAttr<clang::WeakRefAttr>();
  });
}

// The name of the linker that a weakref is of, or an empty one.
llvm::StringRef GetWeakRefTarget(const clang::Decl *decl) {
  decl = decl->getMostRecentDecl();
  auto *attr = decl->getAttr<clang::WeakRefAttr>();
  if (!attr) {
    return {};
  }
  auto *alias = decl->getAttr<clang::AliasAttr>();
  return alias ? alias->getAliasee() : attr->getAliasee();
}

bool HasStrongDefinition(llvm::StringRef name) {
  auto it = definitions.find(name);
  return it != definitions.end() && !it->second.is_weak;
}

// The functions and variables of a translation unit that the linker knows.
class SymbolVisitor : public clang::RecursiveASTVisitor<SymbolVisitor> {
public:
  bool VisitFunctionDecl(clang::FunctionDecl *function) {
    if (!function->isTemplated()) {
      Add(function, function->doesThisDeclarationHaveABody());
    }
    return true;
  }

  bool VisitVarDecl(clang::VarDecl *var) {
    if (var->isFileVarDecl() && !var->isTemplated()) {
      Add(var, var->isThisDeclarationADefinition() !=
                   clang::VarDecl::DeclarationOnly);
    }
    return true;
  }

  // The function bodies declare nothing that matters here.
  bool TraverseStmt(clang::Stmt *) { return true; }

  const auto &GetDefined() const { return defined_; }
  const auto &GetAliases() const { return aliases_; }

private:
  void Add(clang::ValueDecl *decl, bool is_definition) {
    if (decl->hasAttr<clang::AliasAttr>()) {
      aliases_.push_back(decl);
    } else if (is_definition) {
      defined_.push_back(decl);
    }
  }

  std::vector<clang::ValueDecl *> defined_;
  std::vector<clang::ValueDecl *> aliases_;
};

// The definitions of a translation unit, by the name of the linker.
class SymbolTable {
public:
  explicit SymbolTable(clang::ASTContext &ctx) : names_(ctx) {
    SymbolVisitor visitor;
    visitor.TraverseDecl(ctx.getTranslationUnitDecl());
    defined_ = visitor.GetDefined();
    for (auto *alias : visitor.GetAliases()) {
      aliases_[GetName(alias)] = alias;
    }
  }

  std::string GetName(const clang::Decl *decl) { return names_.getName(decl); }

  const auto &GetDefined() const { return defined_; }
  const auto &GetAliases() const { return aliases_; }

  clang::ValueDecl *Find(llvm::StringRef name) {
    if (by_name_.empty()) {
      for (auto *decl : defined_) {
        by_name_[GetName(decl)] = decl;
      }
    }
    return by_name_.lookup(name);
  }

  // The definition that an alias in this translation unit is of.
  clang::ValueDecl *GetAliasee(const clang::ValueDecl *alias) {
    for (size_t i = 0; alias && i <= aliases_.size(); ++i) {
      auto name = alias->getAttr<clang::AliasAttr>()->getAliasee();
      if (auto *decl = Find(name)) {
        return decl;
      }
      alias = aliases_.lookup(name);
    }
    return nullptr;
  }

private:
  clang::ASTNameGenerator names_;
  std::vector<clang::ValueDecl *> defined_;
  llvm::StringMap<clang::ValueDecl *> by_name_;
  llvm::StringMap<clang::ValueDecl *> aliases_;
};

class FindAttributes : public clang::RecursiveASTVisitor<FindAttributes> {
public:
  bool VisitFunctionDecl(const clang::FunctionDecl *decl) {
    return Visit(decl);
  }
  bool VisitVarDecl(const clang::VarDecl *decl) { return Visit(decl); }

  bool found = false;

private:
  // Stops at the first one.
  bool Visit(const clang::Decl *decl) {
    auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
    found = decl->hasAttr<clang::WeakAttr>() ||
            decl->hasAttr<clang::AliasAttr>() ||
            decl->hasAttr<clang::WeakRefAttr>() ||
            decl->hasAttr<clang::IFuncAttr>() ||
            (function && function->isTargetMultiVersion());
    return !found;
  }
};

class Resolver : public clang::RecursiveASTVisitor<Resolver> {
public:
  Resolver(clang::Sema &sema, SymbolTable &table)
      : sema_(sema), ctx_(sema.getASTContext()), table_(table) {}

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    if (auto *decl = Resolve(expr->getDecl())) {
      expr->setDecl(decl);
    }
    return true;
  }

  bool VisitImplicitCastExpr(clang::ImplicitCastExpr *cast) {
    auto kind = cast->getCastKind();
    if (kind == clang::CK_FunctionToPointerDecay ||
        kind == clang::CK_ArrayToPointerDecay) {
      if (IsMissing(cast->getSubExpr())) {
        cast->setCastKind(clang::CK_NullToPointer);
        cast->setSubExpr(MakeZero());
      }
    } else if (IsMissing(cast->getSubExpr())) {
      cast->setSubExpr(MakeNullObject(cast->getSubExpr()->getType()));
    }
    return true;
  }

  bool VisitUnaryOperator(clang::UnaryOperator *expr) {
    if (!IsMissing(expr->getSubExpr())) {
      return true;
    }
    if (expr->getOpcode() == clang::UO_AddrOf) {
      expr->setOpcode(clang::UO_Extension);
      expr->setSubExpr(MakeNull(expr->getType()));
    } else {
      expr->setSubExpr(MakeNullObject(expr->getSubExpr()->getType()));
    }
    return true;
  }

  bool VisitMemberExpr(clang::MemberExpr *expr) {
    if (IsMissing(expr->getBase())) {
      expr->setBase(MakeNullObject(expr->getBase()->getType()));
    }
    return true;
  }

  bool VisitBinaryOperator(clang::BinaryOperator *expr) {
    if (IsMissing(expr->getLHS())) {
      expr->setLHS(MakeNullObject(expr->getLHS()->getType()));
    }
    return true;
  }

  bool VisitFunctionDecl(clang::FunctionDecl *function) {
    if (function->hasAttr<clang::IFuncAttr>()) {
      indirect_.push_back(function);
    } else if (function->isTargetMultiVersionDefault() &&
               !clang::isa<clang::CXXMethodDecl>(function) &&
               function->doesThisDeclarationHaveABody()) {
      versioned_.push_back(function);
    }
    return true;
  }

  // Once all the code refers to the default versions.
  void AddBodies() {
    for (auto *function : indirect_) {
      AddIndirectBody(function);
    }
    for (auto *function : versioned_) {
      AddVersions(function);
    }
  }

private:
  // The declaration that code means with decl, if it is another one.
  clang::ValueDecl *Resolve(clang::ValueDecl *decl) {
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
        function && function->isTargetMultiVersion()) {
      return GetDefaultVersion(function);
    }
    auto *last = decl->getMostRecentDecl();
    if (auto name = GetWeakRefTarget(decl); !name.empty()) {
      auto *target = table_.Find(name);
      return target ? target : FindDeclaration(name);
    }
    if (last->hasAttr<clang::AliasAttr>() &&
        !HasStrongDefinition(table_.GetName(decl))) {
      auto *target = table_.GetAliasee(clang::cast<clang::ValueDecl>(last));
      // The code may see another type.
      return target && ctx_.hasSameType(target->getType(), decl->getType())
                 ? target
                 : nullptr;
    }
    return nullptr;
  }

  clang::FunctionDecl *GetDefaultVersion(clang::FunctionDecl *function) {
    if (function->isTargetMultiVersionDefault()) {
      return nullptr;
    }
    clang::FunctionDecl *result = nullptr;
    ctx_.forEachMultiversionedFunctionVersion(
        function, [&](clang::FunctionDecl *version) {
          if (version->isTargetMultiVersionDefault()) {
            result = version;
          }
        });
    return result;
  }

  clang::ValueDecl *FindDeclaration(llvm::StringRef name) {
    auto *unit = ctx_.getTranslationUnitDecl();
    for (auto *decl : unit->lookup(&ctx_.Idents.get(name))) {
      auto *value = clang::dyn_cast<clang::ValueDecl>(decl);
      if (value && !value->hasAttr<clang::WeakRefAttr>()) {
        return value;
      }
    }
    return nullptr;
  }

  // Whether the expression names a weak symbol that nothing defines.
  bool IsMissing(clang::Expr *expr) {
    auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr->IgnoreParens());
    if (!ref) {
      return false;
    }
    // This is before the visit of the reference itself.
    VisitDeclRefExpr(ref);
    auto *decl = ref->getDecl();
    if (!clang::isa<clang::FunctionDecl, clang::VarDecl>(decl)) {
      return false;
    }
    auto it = missing_.try_emplace(decl->getCanonicalDecl(), false);
    if (it.second && IsWeak(decl)) {
      auto name = GetWeakRefTarget(decl).str();
      if (name.empty()) {
        name = table_.GetName(decl);
      }
      auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
      it.first->second =
          !table_.Find(name) && !definitions.contains(name) &&
          !aliases.contains(name) && !(function && function->getBuiltinID()) &&
          !decl->getMostRecentDecl()->hasAttr<clang::IFuncAttr>() &&
          !Mapper::Contains(ctx_, ref);
    }
    return it.first->second;
  }

  clang::Expr *MakeZero() {
    return clang::IntegerLiteral::Create(
        ctx_, llvm::APInt(ctx_.getIntWidth(ctx_.IntTy), 0), ctx_.IntTy, {});
  }

  clang::Expr *MakeNull(clang::QualType type) {
    return clang::ImplicitCastExpr::Create(
        ctx_, type, clang::CK_NullToPointer, MakeZero(), nullptr,
        clang::VK_PRValue, clang::FPOptionsOverride());
  }

  clang::Expr *MakeNullObject(clang::QualType type) {
    return MakeDeref(ctx_, MakeNull(ctx_.getPointerType(type)));
  }

  // The statement that returns the result of callee for the parameters.
  clang::Stmt *MakeForwardingReturn(clang::FunctionDecl *function,
                                    clang::Expr *callee) {
    clang::Sema::ContextRAII context(sema_, function);
    auto loc = function->getLocation();
    std::vector<clang::Expr *> args;
    for (auto *param : function->parameters()) {
      args.push_back(
          sema_.BuildDeclRefExpr(param, param->getType().getNonReferenceType(),
                                 clang::VK_LValue, loc));
    }
    auto call = sema_.BuildCallExpr(nullptr, callee, loc, args, loc);
    return call.isUsable()
               ? clang::ReturnStmt::Create(ctx_, loc, call.get(), nullptr)
               : nullptr;
  }

  static bool CanForward(const clang::FunctionDecl *function) {
    return !function->isVariadic();
  }

  void AddIndirectBody(clang::FunctionDecl *function) {
    auto *resolver = clang::dyn_cast_or_null<clang::FunctionDecl>(
        table_.Find(function->getAttr<clang::IFuncAttr>()->getResolver()));
    if (!resolver || !CanForward(function) || function->hasBody()) {
      return;
    }
    auto loc = function->getLocation();
    auto call = sema_.BuildCallExpr(
        nullptr,
        sema_.BuildDeclRefExpr(resolver, resolver->getType(), clang::VK_LValue,
                               loc),
        loc, {}, loc);
    if (!call.isUsable()) {
      return;
    }
    auto type = ctx_.getPointerType(function->getType());
    clang::Expr *callee = call.get();
    if (!ctx_.hasSameType(callee->getType(), type)) {
      callee = clang::CStyleCastExpr::Create(
          ctx_, type, clang::VK_PRValue, clang::CK_BitCast, callee, nullptr,
          clang::FPOptionsOverride(), ctx_.getTrivialTypeSourceInfo(type), loc,
          loc);
    }
    if (auto *stmt = MakeForwardingReturn(function, callee)) {
      function->dropAttr<clang::IFuncAttr>();
      function->setBody(clang::CompoundStmt::Create(
          ctx_, stmt, clang::FPOptionsOverride(), loc, loc));
    }
  }

  clang::FunctionDecl *GetFeatureCheck() {
    if (!feature_check_) {
      auto id = clang::Builtin::BI__builtin_cpu_supports;
      clang::ASTContext::GetBuiltinTypeError error;
      feature_check_ = sema_.CreateBuiltin(
          &ctx_.Idents.get("__builtin_cpu_supports"),
          ctx_.GetBuiltinType(id, error), id, clang::SourceLocation());
    }
    return feature_check_;
  }

  // The default version calls the best one that the processor supports.
  void AddVersions(clang::FunctionDecl *function) {
    if (!CanForward(function)) {
      return;
    }
    std::vector<std::pair<llvm::APInt, clang::FunctionDecl *>> versions;
    ctx_.forEachMultiversionedFunctionVersion(
        function, [&](clang::FunctionDecl *version) {
          auto *attr = version->getAttr<clang::TargetAttr>();
          // Those for a model of processor aren't chosen.
          if (!attr || attr->isDefaultVersion() || !version->hasBody() ||
              attr->getX86Architecture()) {
            return;
          }
          llvm::SmallVector<llvm::StringRef> features;
          attr->getX86AddedFeatures(features);
          versions.emplace_back(ctx_.getTargetInfo().getFMVPriority(features),
                                version);
        });
    std::ranges::stable_sort(versions, [](const auto &a, const auto &b) {
      return a.first.ugt(b.first);
    });
    auto loc = function->getLocation();
    std::vector<clang::Stmt *> body;
    for (auto &[priority, version] : versions) {
      llvm::SmallVector<llvm::StringRef> features;
      version->getAttr<clang::TargetAttr>()->getX86AddedFeatures(features);
      clang::Expr *condition = nullptr;
      for (auto feature : features) {
        auto *name = clang::StringLiteral::Create(
            ctx_, feature, clang::StringLiteralKind::Ordinary,
            /*Pascal=*/false,
            ctx_.getStringLiteralArrayType(ctx_.CharTy, feature.size()), loc);
        clang::Expr *args[] = {name};
        auto *check = MakeCall(ctx_, GetFeatureCheck(), args);
        auto result = condition ? sema_.BuildBinOp(nullptr, loc, clang::BO_LAnd,
                                                   condition, check)
                                : sema_.PerformContextuallyConvertToBool(check);
        if (!result.isUsable()) {
          return;
        }
        condition = result.get();
      }
      auto *stmt = MakeForwardingReturn(
          function, sema_.BuildDeclRefExpr(version, version->getType(),
                                           clang::VK_LValue, loc));
      if (!condition || !stmt) {
        continue;
      }
      body.push_back(
          clang::IfStmt::Create(ctx_, loc, clang::IfStatementKind::Ordinary,
                                nullptr, nullptr, condition, loc, loc, stmt));
    }
    body.push_back(function->getBody());
    function->setBody(clang::CompoundStmt::Create(
        ctx_, body, clang::FPOptionsOverride(), loc, loc));
  }

  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  SymbolTable &table_;
  llvm::DenseMap<const clang::Decl *, bool> missing_;
  std::vector<clang::FunctionDecl *> indirect_;
  std::vector<clang::FunctionDecl *> versioned_;
  clang::FunctionDecl *feature_check_ = nullptr;
};
} // namespace

void CollectSymbols(clang::ASTContext &ctx) {
  SymbolTable table(ctx);
  std::unique_ptr<clang::MangleContext> mangler(ctx.createMangleContext());
  SetMangleContext(mangler.get());
  for (auto *decl : table.GetDefined()) {
    if (!decl->isExternallyVisible()) {
      continue;
    }
    bool is_weak = IsWeak(decl);
    auto [it, is_new] = definitions.try_emplace(table.GetName(decl));
    if (is_new || (it->second.is_weak && !is_weak)) {
      it->second = {GetSymbol(decl), is_weak};
    }
  }
  for (const auto &[name, alias] : table.GetAliases()) {
    auto *aliasee = table.GetAliasee(alias);
    if (aliasee && alias->isExternallyVisible()) {
      aliases[name] = {GetSymbol(aliasee), IsWeak(alias)};
    }
  }
  SetMangleContext(nullptr);
}

void ResolveSymbols(clang::Sema &sema) {
  auto &ctx = sema.getASTContext();
  FindAttributes attributes;
  attributes.TraverseDecl(ctx.getTranslationUnitDecl());
  if (!attributes.found) {
    return;
  }
  // The pass that does it for all the files isn't run for a single one.
  CollectSymbols(ctx);
  SymbolTable table(ctx);
  Resolver resolver(sema, table);
  resolver.TraverseDecl(ctx.getTranslationUnitDecl());
  resolver.AddBodies();
}

const Symbol *FindAliasedSymbol(const clang::NamedDecl *decl) {
  // If this file declares the target too, the code refers to that.
  if (auto it = definitions.find(GetWeakRefTarget(decl));
      it != definitions.end()) {
    return &it->second.symbol;
  }
  if (aliases.empty() || !decl->isExternallyVisible()) {
    return nullptr;
  }
  auto name = clang::ASTNameGenerator(decl->getASTContext()).getName(decl);
  auto it = aliases.find(name);
  return it != aliases.end() && !HasStrongDefinition(name) ? &it->second.symbol
                                                           : nullptr;
}

bool IsReplacedDefinition(const clang::ValueDecl *decl) {
  return decl->hasAttr<clang::WeakAttr>() && decl->isExternallyVisible() &&
         HasStrongDefinition(
             clang::ASTNameGenerator(decl->getASTContext()).getName(decl));
}

std::string GetVersionSuffix(const clang::FunctionDecl *decl) {
  std::string suffix;
  auto *attr = decl->getAttr<clang::TargetAttr>();
  if (!attr || !decl->isTargetMultiVersion() || attr->isDefaultVersion()) {
    return suffix;
  }
  suffix = "_" + attr->getFeaturesStr().str();
  std::ranges::replace_if(
      suffix, [](unsigned char c) { return !std::isalnum(c); }, '_');
  return suffix;
}
} // namespace cpp2rust
