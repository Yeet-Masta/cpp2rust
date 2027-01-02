// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/allocation.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>

#include <algorithm>
#include <set>
#include <string>

#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
std::set<std::string> replaced;

// The operator and the types of its parameters, as each translation unit has
// its own declarations.
std::string GetKey(const clang::ASTContext &ctx,
                   clang::OverloadedOperatorKind op,
                   llvm::ArrayRef<clang::QualType> params) {
  std::string key = clang::getOperatorSpelling(op);
  for (auto param : params) {
    key += "," + param.getCanonicalType().getAsString();
  }
  return key;
}

std::vector<clang::QualType> GetParams(const clang::FunctionDecl *function) {
  std::vector<clang::QualType> params;
  for (auto *param : function->parameters()) {
    params.push_back(param->getType());
  }
  return params;
}

class ReplacementVisitor
    : public clang::RecursiveASTVisitor<ReplacementVisitor> {
public:
  bool VisitFunctionDecl(const clang::FunctionDecl *decl) {
    if (decl->isThisDeclarationADefinition() &&
        decl->isReplaceableGlobalAllocationFunction() &&
        IsUserDefinedDecl(decl)) {
      replaced.insert(GetKey(decl->getASTContext(),
                             decl->getOverloadedOperator(), GetParams(decl)));
    }
    return true;
  }
};

clang::FunctionDecl *Find(const clang::ASTContext &ctx,
                          clang::OverloadedOperatorKind op,
                          llvm::ArrayRef<clang::QualType> params) {
  auto key = GetKey(ctx, op, params);
  auto name = ctx.DeclarationNames.getCXXOperatorName(op);
  for (auto *decl : ctx.getTranslationUnitDecl()->lookup(name)) {
    auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
    if (function && GetKey(ctx, op, GetParams(function)) == key) {
      return function;
    }
  }
  return nullptr;
}

bool IsMember(const clang::CXXRecordDecl *decl,
              clang::OverloadedOperatorKind op) {
  const auto &ctx = decl->getASTContext();
  auto name = ctx.DeclarationNames.getCXXOperatorName(op);
  return !decl->lookup(name).empty() ||
         llvm::any_of(decl->bases(), [&](const auto &base) {
           auto *record = base.getType()->getAsCXXRecordDecl();
           return record && record->hasDefinition() &&
                  IsMember(record->getDefinition(), op);
         });
}
} // namespace

void CollectAllocationFunctions(clang::ASTContext &ctx) {
  ReplacementVisitor().TraverseDecl(ctx.getTranslationUnitDecl());
}

bool ReplacesAllocationFunctions() { return !replaced.empty(); }

bool IsReplacedAllocationFunction(const clang::FunctionDecl *function) {
  return replaced.contains(GetKey(function->getASTContext(),
                                  function->getOverloadedOperator(),
                                  GetParams(function)));
}

bool HasMemberAllocation(const clang::CXXRecordDecl *decl, bool is_array) {
  decl = decl->getDefinition();
  return decl && !decl->isDependentContext() && IsUserDefinedDecl(decl) &&
         (IsMember(decl, is_array ? clang::OO_Array_New : clang::OO_New) ||
          IsMember(decl, is_array ? clang::OO_Array_Delete : clang::OO_Delete));
}

bool HasOwnAllocation(clang::QualType type, bool is_array, bool is_global) {
  if (type->isArrayType()) {
    type = clang::QualType(type->getBaseElementTypeUnsafe(), 0);
  }
  auto *record = type->getAsCXXRecordDecl();
  if (record && !is_global && HasMemberAllocation(record, is_array)) {
    return true;
  }
  return llvm::any_of(replaced, [&](const std::string &key) {
    return is_array || !llvm::StringRef(key).contains("[]");
  });
}

bool UsesOwnAllocation(const clang::CXXNewExpr *expr) {
  auto *function = expr->getOperatorNew();
  // Those that are made by MakeNew allocate coroutines and exceptions.
  if (!function || expr->getBeginLoc().isInvalid()) {
    return false;
  }
  if (IsPlacementNew(expr)) {
    return expr->isArray();
  }
  return IsUserDefinedDecl(function) ||
         HasOwnAllocation(expr->getAllocatedType(), expr->isArray(),
                          expr->isGlobalNew());
}

bool UsesOwnAllocation(const clang::CXXDeleteExpr *expr) {
  auto *function = expr->getOperatorDelete();
  return function &&
         (IsUserDefinedDecl(function) ||
          HasOwnAllocation(expr->getDestroyedType(), expr->isArrayForm(),
                           expr->isGlobalDelete()));
}

clang::Expr *GetRequestedAlignment(const clang::CXXNewExpr *expr) {
  auto *function = expr->getOperatorNew();
  return function && function->isReplaceableGlobalAllocationFunction() &&
                 expr->getNumPlacementArgs() != 0 &&
                 expr->getPlacementArg(0)->getType()->isAlignValT()
             ? const_cast<clang::Expr *>(expr->getPlacementArg(0))
             : nullptr;
}

clang::FunctionDecl *ResolveAllocationFunction(clang::FunctionDecl *function) {
  if (!function->isReplaceableGlobalAllocationFunction()) {
    return function;
  }
  const auto &ctx = function->getASTContext();
  auto op = function->getOverloadedOperator();
  auto params = GetParams(function);
  auto *resolved = function;
  while (!replaced.contains(GetKey(ctx, op, params))) {
    bool is_delete = op == clang::OO_Delete || op == clang::OO_Array_Delete;
    if (params.size() > 1 && params.back()->isReferenceType()) {
      // The std::nothrow_t.
      params.pop_back();
    } else if (is_delete && params.size() > 1 && !params[1]->isEnumeralType()) {
      // The size.
      params.erase(params.begin() + 1);
    } else if (op == clang::OO_Array_New) {
      op = clang::OO_New;
    } else if (op == clang::OO_Array_Delete) {
      op = clang::OO_Delete;
    } else {
      break;
    }
    if (auto *next = Find(ctx, op, params)) {
      resolved = next;
    }
  }
  return resolved;
}

clang::FunctionDecl *
GetObjectDeallocationFunction(const clang::CXXRecordDecl *decl) {
  auto *dtor = decl->getDestructor();
  auto *function =
      dtor ? const_cast<clang::FunctionDecl *>(dtor->getOperatorDelete())
           : nullptr;
  if (!function) {
    const auto &ctx = decl->getASTContext();
    function = Find(ctx, clang::OO_Delete, {ctx.VoidPtrTy});
  }
  return function ? ResolveAllocationFunction(function) : nullptr;
}

uint64_t GetArrayCookieSize(const clang::ASTContext &ctx, clang::QualType type,
                            const clang::FunctionDecl *operator_new,
                            bool delete_wants_size) {
  if ((operator_new && operator_new->isReservedGlobalPlacementOperator()) ||
      !(delete_wants_size || type.isDestructedType())) {
    return 0;
  }
  return std::max<uint64_t>(
      ctx.getTypeSizeInChars(ctx.getSizeType()).getQuantity(),
      ctx.getTypeAlignInChars(type).getQuantity());
}
} // namespace cpp2rust
