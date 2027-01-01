// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/function_aliases.h"

#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Basic/SourceManager.h>
#include <llvm/ADT/StringMap.h>

#include <string>
#include <utility>
#include <vector>

namespace cpp2rust {
namespace {

// The headers of cpp2rust/library may define one that the system declares.
bool IsOfSystem(const clang::FunctionDecl *function) {
  const auto &src_mgr = function->getASTContext().getSourceManager();
  return function->getIdentifier() && function->isExternC() &&
         llvm::any_of(function->redecls(), [&](const auto *redecl) {
           return src_mgr.isInSystemHeader(redecl->getLocation());
         });
}

clang::QualType WithoutConst(clang::ASTContext &ctx, clang::QualType type) {
  type = type.getCanonicalType().getUnqualifiedType();
  return type->isPointerType()
             ? ctx.getPointerType(WithoutConst(ctx, type->getPointeeType()))
             : type;
}

// Whether the functions take the same, except that only one may have a pointer
// to a constant.
bool HaveSameType(clang::ASTContext &ctx, clang::QualType a,
                  clang::QualType b) {
  auto *left = a->getAs<clang::FunctionProtoType>();
  auto *right = b->getAs<clang::FunctionProtoType>();
  auto is_same = [&](clang::QualType x, clang::QualType y) {
    return ctx.hasSameType(WithoutConst(ctx, x), WithoutConst(ctx, y));
  };
  return left && right && left->isVariadic() == right->isVariadic() &&
         left->getNumParams() == right->getNumParams() &&
         is_same(left->getReturnType(), right->getReturnType()) &&
         llvm::all_of(llvm::zip(left->param_types(), right->param_types()),
                      [&](auto types) {
                        return is_same(std::get<0>(types), std::get<1>(types));
                      });
}

clang::FunctionDecl *FindFunction(clang::ASTContext &ctx, llvm::StringRef name,
                                  clang::QualType type) {
  for (auto *decl :
       ctx.getTranslationUnitDecl()->lookup(&ctx.Idents.get(name))) {
    auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
    if (function && IsOfSystem(function) &&
        HaveSameType(ctx, function->getType(), type)) {
      return function;
    }
  }
  return nullptr;
}

// The names that the function may have without the type or the size in it.
std::vector<std::string> GetPlainNames(llvm::StringRef name) {
  static const llvm::StringMap<std::string> synonyms = {
      {"clearerr_unlocked", "clearerr"},
      {"feof_unlocked", "feof"},
      {"ferror_unlocked", "ferror"},
      {"fflush_unlocked", "fflush"},
      {"fgets_unlocked", "fgets"},
      {"fileno_unlocked", "fileno"},
      {"preadv64v2", "preadv2"},
      {"pthread_mutex_consistent_np", "pthread_mutex_consistent"},
      {"pthread_mutexattr_getrobust_np", "pthread_mutexattr_getrobust"},
      {"pthread_mutexattr_setrobust_np", "pthread_mutexattr_setrobust"},
      {"pthread_yield", "sched_yield"},
      {"pwritev64v2", "pwritev2"},
      {"ssignal", "signal"},
      {"timelocal", "mktime"},
      {"wcstoimax", "wcstol"},
      {"wcstoq", "wcstoll"},
      {"wcstoumax", "wcstoul"},
      {"wcstouq", "wcstoull"},
      {"wcswcs", "wcsstr"},
  };
  if (auto it = synonyms.find(name); it != synonyms.end()) {
    return {it->second};
  }
  std::vector<std::string> names;
  llvm::StringRef stem = name;
  llvm::StringRef tail;
  for (llvm::StringRef suffix : {"_r", "_l"}) {
    if (stem.consume_back(suffix)) {
      tail = suffix;
      break;
    }
  }
  for (const auto &[suffix, letter] :
       std::initializer_list<std::pair<llvm::StringRef, llvm::StringRef>>{
           {"f32x", ""}, {"f64x", "l"}, {"f32", "f"}, {"f64", ""}}) {
    auto base = stem;
    if (!base.consume_back(suffix)) {
      continue;
    }
    // Those that round to a narrower type, like f32addf64, which is fadd.
    if (base.consume_front("f32x") || base.consume_front("f64")) {
      names.push_back(("d" + base + letter + tail).str());
    } else if (base.consume_front("f32")) {
      names.push_back(("f" + base + letter + tail).str());
    } else if (base.ends_with("strto") || base.ends_with("wcsto") ||
               base.ends_with("strfrom")) {
      llvm::StringRef type = letter == "l" ? "ld" : letter == "f" ? "f" : "d";
      names.push_back(
          (base + (base.ends_with("from") && letter == "l" ? "l" : type) + tail)
              .str());
    } else {
      names.push_back((base + letter + tail).str());
    }
    return names;
  }
  if (stem.consume_back("64")) {
    names.push_back((stem + tail).str());
  }
  return names;
}

class AliasResolver : public clang::RecursiveASTVisitor<AliasResolver> {
public:
  explicit AliasResolver(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool VisitDeclRefExpr(clang::DeclRefExpr *ref) {
    auto *function = clang::dyn_cast<clang::FunctionDecl>(ref->getDecl());
    if (!function || !IsOfSystem(function)) {
      return true;
    }
    for (const auto &name : GetPlainNames(function->getName())) {
      if (auto *plain = FindFunction(ctx_, name, function->getType())) {
        ref->setDecl(plain);
        break;
      }
    }
    return true;
  }

private:
  clang::ASTContext &ctx_;
};

// The type with double in place of long double.
clang::QualType ToDouble(clang::ASTContext &ctx, clang::QualType type) {
  type = type.getCanonicalType();
  if (type->isPointerType()) {
    return ctx.getQualifiedType(
        ctx.getPointerType(ToDouble(ctx, type->getPointeeType())),
        type.getQualifiers());
  }
  if (type->isSpecificBuiltinType(clang::BuiltinType::LongDouble)) {
    return ctx.getQualifiedType(ctx.DoubleTy, type.getQualifiers());
  }
  return type;
}

} // namespace

void ResolveFunctionAliases(clang::ASTContext &ctx) {
  AliasResolver(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
}

const clang::FunctionDecl *
GetFunctionForDouble(const clang::FunctionDecl *function) {
  auto &ctx = function->getASTContext();
  auto *proto = function->getType()->getAs<clang::FunctionProtoType>();
  if (!proto || !IsOfSystem(function)) {
    return nullptr;
  }
  llvm::SmallVector<clang::QualType> params;
  for (auto param : proto->param_types()) {
    params.push_back(ToDouble(ctx, param));
  }
  auto type = ctx.getFunctionType(ToDouble(ctx, proto->getReturnType()), params,
                                  proto->getExtProtoInfo());
  auto name = function->getName();
  // As in qecvt.
  if (name.starts_with("q")) {
    return FindFunction(ctx, name.drop_front(), type);
  }
  // As in j0l, lgammal_r, strtold and strfroml.
  for (size_t i = name.size(); i-- > 0;) {
    if (name[i] != 'l') {
      continue;
    }
    for (llvm::StringRef letter : {"", "d"}) {
      auto candidate = (name.take_front(i) + letter + name.drop_front(i + 1));
      if (auto *found = FindFunction(ctx, candidate.str(), type);
          found && found != function) {
        return found;
      }
    }
  }
  return nullptr;
}

} // namespace cpp2rust
