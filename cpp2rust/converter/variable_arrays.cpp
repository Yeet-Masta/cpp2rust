// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/variable_arrays.h"

#include <clang/AST/ExprCXX.h>
#include <clang/AST/StmtCXX.h>
#include <clang/Sema/Sema.h>
#include <llvm/ADT/DenseMap.h>
#include <llvm/ADT/DenseSet.h>
#include <llvm/ADT/STLExtras.h>

#include <format>
#include <vector>

#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
llvm::DenseMap<const clang::VarDecl *, clang::Expr *> array_deletions;

bool IsVariableArray(clang::QualType type) {
  // A deduced type doesn't tell that it is variably modified.
  return type->isArrayType() &&
         type.getCanonicalType()->isVariablyModifiedType();
}

// The type of the elements that are not arrays of variable length.
clang::QualType GetElementType(const clang::ASTContext &ctx,
                               clang::QualType type) {
  while (IsVariableArray(type)) {
    type = ctx.getAsArrayType(type)->getElementType();
  }
  return type;
}

// Whether elements of the type are constructed or destroyed by functions.
bool IsObject(clang::QualType type) {
  auto *record = type->getBaseElementTypeUnsafe()->getAsCXXRecordDecl();
  return record && (!record->hasTrivialDefaultConstructor() ||
                    !record->hasTrivialDestructor());
}

// The types of the translated program.
class TypeFlattener {
public:
  explicit TypeFlattener(clang::ASTContext &ctx) : ctx_(ctx) {}

  clang::QualType Flatten(clang::QualType type) {
    if (type.isNull() || type->isDependentType()) {
      return type;
    }
    auto [it, inserted] = types_.try_emplace(type.getAsOpaquePtr(), type);
    if (!inserted) {
      return it->second;
    }
    auto result = Compute(type);
    types_[type.getAsOpaquePtr()] = result;
    return result;
  }

  bool Changes(clang::QualType type) { return Flatten(type) != type; }

private:
  clang::QualType Compute(clang::QualType type) {
    if (IsVariableArray(type)) {
      return ctx_.getIncompleteArrayType(GetElementType(ctx_, type),
                                         clang::ArraySizeModifier::Normal, 0);
    }
    if (type->isPointerType() || type->isLValueReferenceType() ||
        type->isRValueReferenceType()) {
      auto pointee = type->getPointeeType();
      if (IsVariableArray(pointee)) {
        return ctx_.getQualifiedType(
            ctx_.getPointerType(GetElementType(ctx_, pointee)),
            type.getQualifiers());
      }
      auto flat = Flatten(pointee);
      if (flat == pointee) {
        return type;
      }
      auto result = type->isPointerType() ? ctx_.getPointerType(flat)
                    : type->isLValueReferenceType()
                        ? ctx_.getLValueReferenceType(flat)
                        : ctx_.getRValueReferenceType(flat);
      return ctx_.getQualifiedType(result, type.getQualifiers());
    }
    if (auto *array = ctx_.getAsConstantArrayType(type)) {
      auto element = array->getElementType();
      auto flat = Flatten(element);
      return flat == element
                 ? type
                 : ctx_.getConstantArrayType(flat, array->getSize(), nullptr,
                                             array->getSizeModifier(), 0);
    }
    if (auto *proto = type->getAs<clang::FunctionProtoType>()) {
      auto result = Flatten(proto->getReturnType());
      bool changes = result != proto->getReturnType();
      std::vector<clang::QualType> params;
      for (auto param : proto->param_types()) {
        params.push_back(Flatten(param));
        changes |= params.back() != param;
      }
      return changes ? ctx_.getFunctionType(result, params,
                                            proto->getExtProtoInfo())
                     : type;
    }
    return type;
  }

  clang::ASTContext &ctx_;
  llvm::DenseMap<void *, clang::QualType> types_;
};

// Finds whether a function has types that change, and its variables that may
// change after their initialization.
class UseVisitor : public ProgramVisitor<UseVisitor> {
public:
  UseVisitor(TypeFlattener &types,
             llvm::DenseSet<const clang::ValueDecl *> &modified,
             llvm::DenseSet<const clang::ValueDecl *> &captured)
      : types_(types), modified_(modified), captured_(captured) {}

  // The expression in the location is that before its conversions.
  bool TraverseVariableArrayTypeLoc(clang::VariableArrayTypeLoc loc,
                                    bool /*traverse_qualifier*/) {
    return TraverseTypeLoc(loc.getElementLoc()) &&
           TraverseStmt(loc.getTypePtr()->getSizeExpr());
  }

  bool VisitValueDecl(clang::ValueDecl *decl) {
    found_ |= types_.Changes(decl->getType());
    return true;
  }

  bool VisitLambdaExpr(clang::LambdaExpr *expr) {
    for (const auto &capture : expr->captures()) {
      if (capture.capturesVariable()) {
        captured_.insert(capture.getCapturedVar());
      }
    }
    return true;
  }

  bool VisitExpr(clang::Expr *expr) {
    found_ |= types_.Changes(expr->getType());
    if (auto *cast = llvm::dyn_cast<clang::ImplicitCastExpr>(expr);
        cast && cast->getCastKind() == clang::CK_LValueToRValue) {
      if (auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(
              cast->getSubExpr()->IgnoreParens())) {
        reads_.insert(ref);
      }
    } else if (auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(expr);
               ref && !reads_.contains(ref)) {
      modified_.insert(ref->getDecl());
    } else if (auto *trait =
                   llvm::dyn_cast<clang::UnaryExprOrTypeTraitExpr>(expr)) {
      found_ |= types_.Changes(trait->getTypeOfArgument());
    }
    return true;
  }

  bool Found() const { return found_; }

private:
  TypeFlattener &types_;
  llvm::DenseSet<const clang::ValueDecl *> &modified_;
  llvm::DenseSet<const clang::ValueDecl *> &captured_;
  llvm::DenseSet<const clang::DeclRefExpr *> reads_;
  bool found_ = false;
};

// Rewrites a function. The arrays of variable length that aren't variables
// become pointers to their first elements.
class FunctionFlattener {
public:
  FunctionFlattener(clang::Sema &sema, TypeFlattener &types,
                    clang::FunctionDecl *function)
      : sema_(sema), ctx_(sema.Context), types_(types), function_(function) {}

  void Run() {
    UseVisitor uses(types_, modified_, captured_);
    uses.TraverseDecl(function_);
    if (uses.Found()) {
      RewriteFunction(function_);
    }
  }

private:
  void RewriteFunction(clang::FunctionDecl *function) {
    std::vector<clang::Stmt *> stmts;
    for (auto *param : function->parameters()) {
      BindLengths(param->getType(), stmts);
    }
    if (auto *constructor =
            llvm::dyn_cast<clang::CXXConstructorDecl>(function)) {
      for (auto *init : constructor->inits()) {
        RewriteChildren(init->getInit());
      }
    }
    auto *body = Rewrite(function->getBody());
    if (!stmts.empty()) {
      stmts.push_back(body);
      body = MakeBlock(stmts, body);
    }
    function->setBody(body);
  }

  clang::Stmt *MakeBlock(llvm::ArrayRef<clang::Stmt *> stmts,
                         const clang::Stmt *place) {
    return clang::CompoundStmt::Create(ctx_, stmts, clang::FPOptionsOverride(),
                                       place->getBeginLoc(),
                                       place->getEndLoc());
  }

  // Declares variables for the lengths in a declared type that may change, or
  // that have side effects.
  void BindLengths(clang::QualType type, std::vector<clang::Stmt *> &stmts) {
    if (!types_.Changes(type) && !type->isVariablyModifiedType()) {
      return;
    }
    if (type->isPointerType() || type->isReferenceType()) {
      BindLengths(type->getPointeeType(), stmts);
      return;
    }
    auto *array = ctx_.getAsArrayType(type);
    if (!array) {
      return;
    }
    if (auto *variable = llvm::dyn_cast<clang::VariableArrayType>(array)) {
      auto *length = variable->getSizeExpr();
      if (length && !lengths_.contains(length)) {
        auto *value = ToNumber(RewriteExpr(length), ctx_.getPointerDiffType());
        lengths_[length] =
            IsConstant(length) ? value : AddVariable(value, stmts);
      }
    }
    BindLengths(array->getElementType(), stmts);
  }

  bool IsConstant(clang::Expr *length) const {
    length = length->IgnoreParenImpCasts();
    if (length->isEvaluatable(ctx_)) {
      return true;
    }
    auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(length);
    auto *var = ref ? llvm::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
    // The lambdas capture variables for the lengths.
    return captured_.empty() && var && var->hasLocalStorage() &&
           !var->getType()->isReferenceType() && !modified_.contains(var);
  }

  clang::Expr *AddVariable(clang::Expr *value,
                           std::vector<clang::Stmt *> &stmts) {
    auto loc = value->getBeginLoc();
    auto type = value->getType();
    auto *var = clang::VarDecl::Create(
        ctx_, function_, loc, loc,
        &ctx_.Idents.get(std::format("__length{}", count_++)), type,
        ctx_.getTrivialTypeSourceInfo(type, loc), clang::SC_None);
    var->setInit(value);
    var->setReferenced();
    var->markUsed(ctx_);
    stmts.push_back(new (ctx_)
                        clang::DeclStmt(clang::DeclGroupRef(var), loc, loc));
    return Read(Refer(var, loc));
  }

  clang::Expr *Refer(clang::ValueDecl *var, clang::SourceLocation loc,
                     bool captured = false) {
    return clang::DeclRefExpr::Create(
        ctx_, clang::NestedNameSpecifierLoc(), clang::SourceLocation(), var,
        captured, loc, var->getType().getNonReferenceType(), clang::VK_LValue);
  }

  clang::Expr *MakeCast(clang::Expr *expr, clang::QualType type,
                        clang::CastKind kind) {
    return clang::ImplicitCastExpr::Create(ctx_, type, kind, expr, nullptr,
                                           clang::VK_PRValue,
                                           clang::FPOptionsOverride());
  }

  clang::Expr *Read(clang::Expr *object) {
    return MakeCast(object, object->getType().getUnqualifiedType(),
                    clang::CK_LValueToRValue);
  }

  clang::Expr *ToNumber(clang::Expr *expr, clang::QualType type) {
    return ctx_.hasSameUnqualifiedType(expr->getType(), type)
               ? expr
               : MakeCast(expr, type, clang::CK_IntegralCast);
  }

  clang::Expr *MakeParen(clang::Expr *expr) {
    return new (ctx_)
        clang::ParenExpr(expr->getBeginLoc(), expr->getEndLoc(), expr);
  }

  clang::Expr *MakeBinary(clang::Expr *lhs, clang::BinaryOperatorKind opcode,
                          clang::Expr *rhs, clang::QualType type) {
    return MakeParen(clang::BinaryOperator::Create(
        ctx_, lhs, rhs, opcode, type, clang::VK_PRValue, clang::OK_Ordinary,
        lhs->getBeginLoc(), clang::FPOptionsOverride()));
  }

  // The number of elements of the array, as a ptrdiff_t.
  clang::Expr *GetCount(clang::QualType type, clang::SourceLocation loc) {
    auto number = ctx_.getPointerDiffType();
    clang::Expr *count = nullptr;
    while (IsVariableArray(type)) {
      auto *array = ctx_.getAsArrayType(type);
      clang::Expr *length = nullptr;
      if (auto *constant = llvm::dyn_cast<clang::ConstantArrayType>(array)) {
        length = clang::IntegerLiteral::Create(
            ctx_, constant->getSize().zextOrTrunc(ctx_.getIntWidth(number)),
            number, loc);
      } else if (auto *variable =
                     llvm::dyn_cast<clang::VariableArrayType>(array)) {
        auto *expr = variable->getSizeExpr();
        auto it = lengths_.find(expr);
        // That of a type that isn't in a declaration is evaluated here.
        length = it != lengths_.end() ? it->second
                                      : ToNumber(RewriteExpr(expr), number);
      } else {
        llvm::report_fatal_error("an array of unknown length");
      }
      count = count ? MakeBinary(count, clang::BO_Mul, length, number) : length;
      type = array->getElementType();
    }
    return count;
  }

  // The index in a flat array of the element of an array of these arrays.
  clang::Expr *Scale(clang::Expr *index, clang::QualType array) {
    return MakeBinary(ToNumber(index, ctx_.getPointerDiffType()), clang::BO_Mul,
                      GetCount(array, index->getBeginLoc()),
                      ctx_.getPointerDiffType());
  }

  clang::Expr *ToPointer(clang::Expr *array) {
    auto type = array->getType();
    if (!type->isArrayType()) {
      return array->isGLValue() ? Read(array) : array;
    }
    return MakeCast(
        array, ctx_.getPointerType(ctx_.getAsArrayType(type)->getElementType()),
        clang::CK_ArrayToPointerDecay);
  }

  clang::Expr *RewriteExpr(clang::Expr *expr) {
    return llvm::cast_or_null<clang::Expr>(Rewrite(expr));
  }

  void RewriteVariable(clang::VarDecl *var) {
    auto type = var->getType();
    auto loc = var->getLocation();
    if (var->hasInit()) {
      auto *init = var->getInit();
      if (type->isReferenceType() && IsVariableArray(type->getPointeeType())) {
        var->setInit(ToPointer(RewriteExpr(init->IgnoreImplicit())));
      } else if (IsVariableArray(type) &&
                 llvm::isa<clang::InitListExpr>(init->IgnoreImplicit())) {
        // Only an empty list can initialize it.
        var->setInit(nullptr);
      } else {
        var->setInit(RewriteExpr(init));
      }
    }
    if (IsVariableArray(type)) {
      SetType(var, ctx_.getVariableArrayType(
                       GetElementType(ctx_, type), GetCount(type, loc),
                       clang::ArraySizeModifier::Normal, 0));
    } else if (types_.Changes(type)) {
      SetType(var, types_.Flatten(type));
    }
  }

  void SetType(clang::VarDecl *var, clang::QualType type) {
    var->setType(type);
    var->setTypeSourceInfo(
        ctx_.getTrivialTypeSourceInfo(type, var->getLocation()));
  }

  void RewriteDecls(clang::DeclStmt *stmt, std::vector<clang::Stmt *> &before) {
    for (auto *decl : stmt->decls()) {
      if (auto *var = llvm::dyn_cast<clang::VarDecl>(decl)) {
        BindLengths(var->getType(), before);
        if (IsVariableArray(var->getType()) &&
            (captured_.contains(var) ||
             IsObject(GetElementType(ctx_, var->getType())))) {
          SplitVariable(var, before);
          continue;
        }
        RewriteVariable(var);
      } else if (auto *name = llvm::dyn_cast<clang::TypedefNameDecl>(decl)) {
        BindLengths(name->getUnderlyingType(), before);
      }
    }
  }

  // Gives the variable the address of an array that another variable holds. If
  // that has objects, new allocates it, and the other variable deletes it.
  void SplitVariable(clang::VarDecl *var, std::vector<clang::Stmt *> &before) {
    auto loc = var->getLocation();
    auto element = GetElementType(ctx_, var->getType());
    auto type = ctx_.getPointerType(element);
    bool is_object = IsObject(element);
    auto owner_type =
        is_object
            ? type
            : ctx_.getVariableArrayType(element, GetCount(var->getType(), loc),
                                        clang::ArraySizeModifier::Normal, 0);
    auto *owner = clang::VarDecl::Create(
        ctx_, function_, loc, loc,
        &ctx_.Idents.get(std::format("__array{}", count_++)), owner_type,
        ctx_.getTrivialTypeSourceInfo(owner_type, loc), clang::SC_None);
    if (is_object) {
      AllocateObjects(owner, element, GetCount(var->getType(), loc));
    }
    owner->setReferenced();
    owner->markUsed(ctx_);
    before.push_back(new (ctx_)
                         clang::DeclStmt(clang::DeclGroupRef(owner), loc, loc));
    SetType(var, type);
    var->setInit(ToPointer(Refer(owner, loc)));
  }

  void AllocateObjects(clang::VarDecl *owner, clang::QualType element,
                       clang::Expr *count) {
    auto loc = owner->getLocation();
    auto allocation =
        sema_.BuildCXXNew(loc, /*UseGlobal=*/true, loc, {}, loc, loc, element,
                          ctx_.getTrivialTypeSourceInfo(element, loc), count,
                          clang::SourceRange(), nullptr);
    if (allocation.isInvalid()) {
      llvm::report_fatal_error("the array can't be allocated");
    }
    owner->setInit(allocation.get());
    auto deletion = sema_.ActOnCXXDelete(loc, /*UseGlobal=*/true,
                                         /*ArrayForm=*/true, Refer(owner, loc));
    if (deletion.isInvalid()) {
      llvm::report_fatal_error("the array can't be deleted");
    }
    array_deletions[owner] = deletion.get();
  }

  void RewriteChildren(clang::Stmt *stmt) {
    for (auto &child : stmt->children()) {
      child = Rewrite(child);
    }
  }

  clang::Stmt *RewriteBlock(clang::CompoundStmt *block) {
    std::vector<clang::Stmt *> stmts;
    for (auto *stmt : block->body()) {
      if (auto *decls = llvm::dyn_cast<clang::DeclStmt>(stmt)) {
        RewriteDecls(decls, stmts);
        stmts.push_back(decls);
      } else {
        stmts.push_back(Rewrite(stmt));
      }
    }
    if (stmts.size() != block->size()) {
      return MakeBlock(stmts, block);
    }
    std::ranges::copy(stmts, block->body_begin());
    return block;
  }

  // A lambda that refers to an array captures its variable, a pointer, and the
  // variables of the lengths.
  clang::Stmt *RewriteLambda(clang::LambdaExpr *lambda) {
    auto *record = lambda->getLambdaClass();
    std::vector<clang::LambdaCapture> captures;
    std::vector<clang::Expr *> inits;
    std::vector<clang::QualType> types;
    std::vector<clang::LambdaCapture> length_captures;
    std::vector<clang::Expr *> length_inits;
    auto outer_lengths = lengths_;
    auto init = lambda->capture_init_begin();
    std::vector<clang::FieldDecl *> fields(record->field_begin(),
                                           record->field_end());
    bool changes = false;
    for (auto [capture, field] : llvm::zip_equal(record->captures(), fields)) {
      auto *value = *init++;
      auto loc = capture.getLocation();
      if (capture.capturesVLAType()) {
        changes = true;
        auto *length = field->getCapturedVLAType()->getSizeExpr();
        value = outer_lengths.lookup(length);
        auto *ref = value ? llvm::dyn_cast<clang::DeclRefExpr>(
                                value->IgnoreParenImpCasts())
                          : nullptr;
        if (!ref) {
          llvm::report_fatal_error("the captured length has no variable");
        }
        length_captures.emplace_back(loc, /*Implicit=*/true, clang::LCK_ByCopy,
                                     ref->getDecl());
        length_inits.push_back(value);
        lengths_[length] = Read(Refer(ref->getDecl(), loc, /*captured=*/true));
        continue;
      }
      auto type = field->getType();
      if (type->isReferenceType() && IsVariableArray(type->getPointeeType())) {
        auto *ref = llvm::cast<clang::DeclRefExpr>(value->IgnoreParens());
        ref->setType(ref->getDecl()->getType());
        type = ctx_.getLValueReferenceType(ref->getType());
      } else {
        value = RewriteExpr(value);
        type = types_.Flatten(type);
      }
      changes |= type != field->getType();
      captures.push_back(capture);
      inits.push_back(value);
      types.push_back(type);
    }
    for (auto [capture, value] :
         llvm::zip_equal(length_captures, length_inits)) {
      captures.push_back(capture);
      inits.push_back(value);
      types.push_back(value->getType().withConst());
    }
    std::ranges::copy(inits, lambda->capture_init_begin());
    if (changes) {
      for (auto *field : fields) {
        record->removeDecl(field);
      }
      for (auto [capture, type] : llvm::zip_equal(captures, types)) {
        auto loc = capture.getLocation();
        auto *field = clang::FieldDecl::Create(
            ctx_, record, loc, loc, nullptr, type,
            ctx_.getTrivialTypeSourceInfo(type, loc), nullptr,
            /*Mutable=*/false, clang::ICIS_NoInit);
        field->setImplicit(true);
        field->setAccess(clang::AS_private);
        record->addDecl(field);
      }
      // The class keeps its first list.
      std::ranges::copy(captures, const_cast<clang::LambdaCapture *>(
                                      record->captures_begin()));
      record->setCaptures(ctx_, captures);
    }
    if (auto *generic = record->getDependentLambdaCallOperator()) {
      for (auto *instance : generic->specializations()) {
        if (instance->hasBody()) {
          RewriteFunction(instance);
        }
      }
    } else {
      RewriteFunction(lambda->getCallOperator());
    }
    lengths_ = std::move(outer_lengths);
    return lambda;
  }

  clang::Stmt *Rewrite(clang::Stmt *stmt) {
    if (!stmt) {
      return nullptr;
    }
    if (auto *block = llvm::dyn_cast<clang::CompoundStmt>(stmt)) {
      return RewriteBlock(block);
    }
    if (auto *decls = llvm::dyn_cast<clang::DeclStmt>(stmt)) {
      std::vector<clang::Stmt *> before;
      RewriteDecls(decls, before);
      if (before.empty()) {
        return decls;
      }
      llvm::report_fatal_error(
          "an array whose length is computed in the header of a statement");
    }
    if (auto *lambda = llvm::dyn_cast<clang::LambdaExpr>(stmt)) {
      return RewriteLambda(lambda);
    }
    if (auto *list = llvm::dyn_cast<clang::InitListExpr>(stmt)) {
      for (auto *form : {list->getSemanticForm(), list->getSyntacticForm()}) {
        if (form && form != list) {
          RewriteChildren(form);
        }
      }
    }
    auto *expr = llvm::dyn_cast<clang::Expr>(stmt);
    if (!expr) {
      RewriteChildren(stmt);
      return stmt;
    }
    // Before that of its operands changes.
    auto type = expr->getType();
    if (auto *trait = llvm::dyn_cast<clang::UnaryExprOrTypeTraitExpr>(expr)) {
      return RewriteTrait(trait);
    }
    if (auto *result = RewriteOperator(expr)) {
      return result;
    }
    RewriteChildren(expr);
    if (types_.Changes(type)) {
      expr->setType(types_.Flatten(type));
      if (auto *cast = llvm::dyn_cast<clang::CastExpr>(expr);
          cast &&
          !ctx_.hasSimilarType(expr->getType(),
                               cast->getSubExpr()->getType()) &&
          cast->getSubExpr()->getType()->isPointerType() &&
          cast->getCastKind() == clang::CK_NoOp) {
        // From a pointer to an array of constant length.
        cast->setCastKind(clang::CK_BitCast);
      }
      if (auto *cast = llvm::dyn_cast<clang::ExplicitCastExpr>(expr)) {
        cast->setTypeInfoAsWritten(ctx_.getTrivialTypeSourceInfo(
            expr->getType(), expr->getBeginLoc()));
      }
    }
    return expr;
  }

  static clang::QualType GetArrayPointee(clang::QualType type) {
    if (!type->isPointerType() || !IsVariableArray(type->getPointeeType())) {
      return {};
    }
    return type->getPointeeType();
  }

  clang::Expr *RewriteTrait(clang::UnaryExprOrTypeTraitExpr *expr) {
    auto type = expr->getTypeOfArgument().getNonReferenceType();
    auto loc = expr->getBeginLoc();
    if (!IsVariableArray(type)) {
      if (!types_.Changes(type)) {
        return expr;
      }
      return MakeTrait(expr, types_.Flatten(type));
    }
    auto *size = MakeTrait(expr, GetElementType(ctx_, type));
    return expr->getKind() == clang::UETT_SizeOf
               ? MakeBinary(ToNumber(GetCount(type, loc), expr->getType()),
                            clang::BO_Mul, size, expr->getType())
               : size;
  }

  clang::Expr *MakeTrait(clang::UnaryExprOrTypeTraitExpr *expr,
                         clang::QualType type) {
    auto loc = expr->getBeginLoc();
    return new (ctx_) clang::UnaryExprOrTypeTraitExpr(
        expr->getKind(), ctx_.getTrivialTypeSourceInfo(type, loc),
        expr->getType(), loc, loc);
  }

  // Those with an array of variable length, or a pointer to one, else null.
  clang::Expr *RewriteOperator(clang::Expr *expr) {
    auto type = expr->getType();
    if (auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(expr)) {
      auto *decl = ref->getDecl();
      if (decl->getType()->isPointerType() && IsVariableArray(type)) {
        // It was a reference.
        ref->setType(decl->getType());
        return ToPointer(ref);
      }
      if (IsVariableArray(type)) {
        ref->setType(decl->getType());
        return ref;
      }
      return nullptr;
    }
    if (auto *paren = llvm::dyn_cast<clang::ParenExpr>(expr);
        paren && IsVariableArray(type)) {
      return MakeParen(RewriteExpr(paren->getSubExpr()));
    }
    if (auto *subscript = llvm::dyn_cast<clang::ArraySubscriptExpr>(expr)) {
      if (!IsVariableArray(type)) {
        return nullptr;
      }
      return MakeOffset(RewriteExpr(subscript->getBase()), clang::BO_Add,
                        Scale(RewriteExpr(subscript->getIdx()), type));
    }
    if (auto *cast = llvm::dyn_cast<clang::CastExpr>(expr)) {
      auto *sub_expr = cast->getSubExpr();
      if (!IsVariableArray(sub_expr->getType())) {
        return nullptr;
      }
      if (cast->getCastKind() == clang::CK_ArrayToPointerDecay) {
        return ToPointer(RewriteExpr(sub_expr));
      }
      return cast->getCastKind() == clang::CK_NoOp ? RewriteExpr(sub_expr)
                                                   : nullptr;
    }
    if (auto *unary = llvm::dyn_cast<clang::UnaryOperator>(expr)) {
      return RewriteUnary(unary);
    }
    if (auto *binary = llvm::dyn_cast<clang::BinaryOperator>(expr)) {
      return RewriteBinary(binary);
    }
    return nullptr;
  }

  clang::Expr *MakeOffset(clang::Expr *pointer, clang::BinaryOperatorKind op,
                          clang::Expr *index) {
    return MakeBinary(pointer, op, index, pointer->getType());
  }

  clang::Expr *RewriteUnary(clang::UnaryOperator *expr) {
    auto *sub_expr = expr->getSubExpr();
    auto type = sub_expr->getType();
    if (expr->getOpcode() == clang::UO_AddrOf && IsVariableArray(type)) {
      return ToPointer(RewriteExpr(sub_expr));
    }
    auto array = GetArrayPointee(type);
    if (array.isNull()) {
      return nullptr;
    }
    if (expr->getOpcode() == clang::UO_Deref) {
      return RewriteExpr(sub_expr);
    }
    if (!expr->isIncrementDecrementOp()) {
      return nullptr;
    }
    auto loc = expr->getBeginLoc();
    auto *object = RewriteExpr(sub_expr);
    auto pointer = object->getType();
    auto *step = GetCount(array, loc);
    bool is_c = !ctx_.getLangOpts().CPlusPlus;
    auto *update = MakeParen(clang::CompoundAssignOperator::Create(
        ctx_, object, step,
        expr->isIncrementOp() ? clang::BO_AddAssign : clang::BO_SubAssign,
        pointer, is_c ? clang::VK_PRValue : clang::VK_LValue,
        clang::OK_Ordinary, loc, clang::FPOptionsOverride(), pointer, pointer));
    if (expr->isPrefix()) {
      return update;
    }
    return MakeOffset(update->isGLValue() ? Read(update) : update,
                      expr->isIncrementOp() ? clang::BO_Sub : clang::BO_Add,
                      step);
  }

  clang::Expr *RewriteBinary(clang::BinaryOperator *expr) {
    if (!expr->isAdditiveOp() && expr->getOpcode() != clang::BO_AddAssign &&
        expr->getOpcode() != clang::BO_SubAssign) {
      return nullptr;
    }
    auto left = GetArrayPointee(expr->getLHS()->getType());
    auto right = GetArrayPointee(expr->getRHS()->getType());
    if (left.isNull() && right.isNull()) {
      return nullptr;
    }
    auto *lhs = RewriteExpr(expr->getLHS());
    auto *rhs = RewriteExpr(expr->getRHS());
    if (!left.isNull() && !right.isNull()) {
      return MakeBinary(MakeBinary(lhs, clang::BO_Sub, rhs, expr->getType()),
                        clang::BO_Div, GetCount(left, expr->getBeginLoc()),
                        expr->getType());
    }
    if (left.isNull()) {
      return MakeOffset(rhs, clang::BO_Add, Scale(lhs, right));
    }
    if (auto *compound = llvm::dyn_cast<clang::CompoundAssignOperator>(expr)) {
      compound->setLHS(lhs);
      compound->setRHS(Scale(rhs, left));
      compound->setType(lhs->getType());
      compound->setComputationLHSType(lhs->getType());
      compound->setComputationResultType(lhs->getType());
      return compound;
    }
    return MakeOffset(lhs, expr->getOpcode(), Scale(rhs, left));
  }

  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  TypeFlattener &types_;
  clang::FunctionDecl *function_;
  // The variables that are assigned, or whose address is taken.
  llvm::DenseSet<const clang::ValueDecl *> modified_;
  // The variables that lambdas capture.
  llvm::DenseSet<const clang::ValueDecl *> captured_;
  // The values of the lengths in the declared types, by their expressions.
  llvm::DenseMap<const clang::Expr *, clang::Expr *> lengths_;
  unsigned count_ = 0;
};

class ArrayVisitor : public ProgramVisitor<ArrayVisitor> {
public:
  explicit ArrayVisitor(clang::Sema &sema)
      : sema_(sema), ctx_(sema.Context), types_(ctx_) {}

  // It is rewritten with the function that has it, if any.
  bool TraverseLambdaExpr(clang::LambdaExpr *lambda) {
    auto *record = lambda->getLambdaClass();
    if (record->getParentFunctionOrMethod()) {
      return true;
    }
    if (auto *generic = record->getDependentLambdaCallOperator()) {
      llvm::append_range(functions_, generic->specializations());
    } else {
      functions_.push_back(lambda->getCallOperator());
    }
    return true;
  }

  bool VisitFunctionDecl(clang::FunctionDecl *function) {
    if (function->isDependentContext()) {
      return true;
    }
    functions_.push_back(function);
    return true;
  }

  bool VisitDeclaratorDecl(clang::DeclaratorDecl *decl) {
    if (!decl->getDeclContext()->isFunctionOrMethod()) {
      decls_.push_back(decl);
    }
    return true;
  }

  void Run() {
    TraverseDecl(ctx_.getTranslationUnitDecl());
    for (auto *function : functions_) {
      if (function->doesThisDeclarationHaveABody()) {
        FunctionFlattener(sema_, types_, function).Run();
      }
    }
    for (auto *function : functions_) {
      for (auto *param : function->parameters()) {
        decls_.push_back(param);
      }
    }
    for (auto *decl : decls_) {
      if (types_.Changes(decl->getType())) {
        decl->setType(types_.Flatten(decl->getType()));
        decl->setTypeSourceInfo(ctx_.getTrivialTypeSourceInfo(
            decl->getType(), decl->getLocation()));
      }
    }
  }

private:
  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  TypeFlattener types_;
  std::vector<clang::FunctionDecl *> functions_;
  std::vector<clang::DeclaratorDecl *> decls_;
};
} // namespace

void FlattenVariableArrays(clang::Sema &sema) {
  array_deletions.clear();
  ArrayVisitor(sema).Run();
}

clang::Expr *GetArrayDeletion(const clang::VarDecl *var) {
  return array_deletions.lookup(var);
}
} // namespace cpp2rust
