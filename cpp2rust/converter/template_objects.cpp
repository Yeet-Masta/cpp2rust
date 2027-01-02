// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/template_objects.h"

#include <clang/AST/DeclTemplate.h>
#include <clang/AST/Expr.h>
#include <clang/AST/ExprCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Basic/SourceManager.h>

#include <format>
#include <vector>

#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
// Makes the expressions that evaluate to constants, or null if there is none.
class ConstantBuilder {
public:
  ConstantBuilder(clang::ASTContext &ctx, clang::SourceLocation loc)
      : ctx_(ctx), loc_(loc) {}

  clang::Expr *Make(const clang::APValue &value, clang::QualType type) {
    type = type.getUnqualifiedType();
    switch (value.getKind()) {
    case clang::APValue::Int:
      return MakeInt(value.getInt(), type);
    case clang::APValue::Float:
      return clang::FloatingLiteral::Create(ctx_, value.getFloat(),
                                            /*isexact=*/true, type, loc_);
    case clang::APValue::Array:
      return MakeArray(value, type);
    case clang::APValue::Struct:
      return MakeStruct(value, type);
    case clang::APValue::Union: {
      auto *field = value.getUnionField();
      if (!field) {
        return MakeList({}, type);
      }
      auto *init = Make(value.getUnionValue(), field->getType());
      if (!init) {
        return nullptr;
      }
      auto *list = MakeList({init}, type);
      list->setInitializedFieldInUnion(const_cast<clang::FieldDecl *>(field));
      return list;
    }
    case clang::APValue::LValue:
      return MakeAddress(value, type);
    case clang::APValue::MemberPointer:
      return MakeMemberPointer(value, type);
    default:
      return nullptr;
    }
  }

private:
  clang::Expr *MakeInt(const llvm::APSInt &value, clang::QualType type) {
    if (type->isBooleanType()) {
      return new (ctx_) clang::CXXBoolLiteralExpr(!value.isZero(), type, loc_);
    }
    auto number = type;
    if (auto *decl = type->getAsEnumDecl()) {
      number = decl->getIntegerType();
    }
    if (number->isBitIntType() || ctx_.isPromotableIntegerType(number) ||
        number->isAnyCharacterType()) {
      bool fits = ctx_.getIntWidth(number) <= ctx_.getIntWidth(ctx_.IntTy);
      number = fits ? ctx_.IntTy : ctx_.LongLongTy;
    }
    clang::Expr *expr = clang::IntegerLiteral::Create(
        ctx_, value.extOrTrunc(ctx_.getIntWidth(number)), number, loc_);
    if (!ctx_.hasSameType(number, type)) {
      expr = clang::CStyleCastExpr::Create(
          ctx_, type, clang::VK_PRValue, clang::CK_IntegralCast, expr, nullptr,
          clang::FPOptionsOverride(), ctx_.getTrivialTypeSourceInfo(type), loc_,
          loc_);
    }
    return expr;
  }

  clang::InitListExpr *MakeList(llvm::ArrayRef<clang::Expr *> inits,
                                clang::QualType type) {
    auto *list = new (ctx_)
        clang::InitListExpr(ctx_, loc_, inits, loc_, /*isExplicit=*/true);
    list->setType(type);
    return list;
  }

  clang::Expr *MakeArray(const clang::APValue &value, clang::QualType type) {
    auto element = ctx_.getAsArrayType(type)->getElementType();
    std::vector<clang::Expr *> inits;
    for (unsigned i = 0; i < value.getArrayInitializedElts(); ++i) {
      inits.push_back(Make(value.getArrayInitializedElt(i), element));
      if (!inits.back()) {
        return nullptr;
      }
    }
    auto *list = MakeList(inits, type);
    if (value.hasArrayFiller()) {
      auto *filler = Make(value.getArrayFiller(), element);
      if (!filler) {
        return nullptr;
      }
      list->setArrayFiller(filler);
    }
    return list;
  }

  clang::Expr *MakeStruct(const clang::APValue &value, clang::QualType type) {
    auto *record = type->getAsCXXRecordDecl();
    std::vector<clang::Expr *> inits;
    auto add = [&](const clang::APValue &part, clang::QualType part_type) {
      inits.push_back(Make(part, part_type));
      return inits.back() != nullptr;
    };
    unsigned i = 0;
    for (const auto &base : record->bases()) {
      if (!add(value.getStructBase(i++), base.getType())) {
        return nullptr;
      }
    }
    for (auto *field : record->fields()) {
      if (!field->isUnnamedBitField() &&
          !add(value.getStructField(field->getFieldIndex()),
               field->getType())) {
        return nullptr;
      }
    }
    return record->isInStdNamespace() && record->getName() == "pair"
               ? MakePair(record, inits)
               : MakeList(inits, type);
  }

  // The pairs of the library are constructed, as they have no members in Rust.
  clang::Expr *MakePair(clang::CXXRecordDecl *record,
                        llvm::ArrayRef<clang::Expr *> inits) {
    auto members = inits.take_back(2);
    for (auto *ctor : record->ctors()) {
      if (ctor->getNumParams() != 2) {
        continue;
      }
      std::vector<clang::Expr *> args;
      for (auto [param, member] : llvm::zip(ctor->parameters(), members)) {
        auto type = param->getType();
        if (type->isLValueReferenceType() &&
            ctx_.hasSameUnqualifiedType(type->getPointeeType(),
                                        member->getType())) {
          args.push_back(new (ctx_) clang::MaterializeTemporaryExpr(
              type->getPointeeType(), member,
              /*BoundToLvalueReference=*/true));
        }
      }
      if (args.size() == 2) {
        return MakeConstructExpr(ctx_, ctx_.getCanonicalTagType(record), ctor,
                                 args);
      }
    }
    return nullptr;
  }

  clang::Expr *MakeRef(clang::ValueDecl *decl, clang::ExprValueKind kind) {
    decl->markUsed(ctx_);
    return clang::DeclRefExpr::Create(
        ctx_, clang::NestedNameSpecifierLoc(), clang::SourceLocation(), decl,
        /*RefersToEnclosingVariableOrCapture=*/false, loc_,
        decl->getType().getNonReferenceType(), kind);
  }

  clang::Expr *AddressOf(clang::Expr *expr, clang::QualType type) {
    return clang::UnaryOperator::Create(ctx_, expr, clang::UO_AddrOf, type,
                                        clang::VK_PRValue, clang::OK_Ordinary,
                                        loc_, /*CanOverflow=*/false,
                                        clang::FPOptionsOverride());
  }

  clang::Expr *MakeNull(clang::QualType type) {
    auto *null = new (ctx_) clang::CXXNullPtrLiteralExpr(ctx_.NullPtrTy, loc_);
    if (type->isNullPtrType()) {
      return null;
    }
    return clang::ImplicitCastExpr::Create(
        ctx_, type,
        type->isMemberPointerType() ? clang::CK_NullToMemberPointer
                                    : clang::CK_NullToPointer,
        null, nullptr, clang::VK_PRValue, clang::FPOptionsOverride());
  }

  // The address of an object, a part of one, or a function.
  clang::Expr *MakeAddress(const clang::APValue &value, clang::QualType type) {
    if (value.isNullPointer()) {
      return MakeNull(type);
    }
    auto *decl = value.getLValueBase().dyn_cast<const clang::ValueDecl *>();
    if (!decl || !value.hasLValuePath() || value.isLValueOnePastTheEnd()) {
      return nullptr;
    }
    auto *expr =
        MakeRef(const_cast<clang::ValueDecl *>(decl), clang::VK_LValue);
    for (auto entry : value.getLValuePath()) {
      if (auto *array = ctx_.getAsArrayType(expr->getType())) {
        auto element = array->getElementType();
        auto *decayed = clang::ImplicitCastExpr::Create(
            ctx_, ctx_.getPointerType(element), clang::CK_ArrayToPointerDecay,
            expr, nullptr, clang::VK_PRValue, clang::FPOptionsOverride());
        auto *index = clang::IntegerLiteral::Create(
            ctx_, llvm::APInt(64, entry.getAsArrayIndex()), ctx_.LongTy, loc_);
        expr = new (ctx_)
            clang::ArraySubscriptExpr(decayed, index, element, clang::VK_LValue,
                                      clang::OK_Ordinary, loc_);
        continue;
      }
      auto *field = clang::dyn_cast<clang::FieldDecl>(
          entry.getAsBaseOrMember().getPointer());
      if (!field) {
        return nullptr;
      }
      expr = clang::MemberExpr::CreateImplicit(
          ctx_, expr, /*IsArrow=*/false, const_cast<clang::FieldDecl *>(field),
          ctx_.getCVRQualifiedType(field->getType(),
                                   expr->getType().getCVRQualifiers()),
          clang::VK_LValue, clang::OK_Ordinary);
    }
    return type->isReferenceType() ? expr : AddressOf(expr, type);
  }

  clang::Expr *MakeMemberPointer(const clang::APValue &value,
                                 clang::QualType type) {
    auto *member = value.getMemberPointerDecl();
    if (!member) {
      return MakeNull(type);
    }
    if (!value.getMemberPointerPath().empty()) {
      return nullptr;
    }
    return AddressOf(MakeRef(const_cast<clang::ValueDecl *>(member),
                             clang::isa<clang::CXXMethodDecl>(member)
                                 ? clang::VK_PRValue
                                 : clang::VK_LValue),
                     type);
  }

  clang::ASTContext &ctx_;
  clang::SourceLocation loc_;
};

class ObjectVisitor : public clang::RecursiveASTVisitor<ObjectVisitor> {
public:
  explicit ObjectVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }
  bool shouldVisitImplicitCode() const { return true; }

  void Run() {
    auto *unit = ctx_.getTranslationUnitDecl();
    TraverseDecl(unit);
    for (auto *var : vars_) {
      unit->addDecl(var);
    }
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    auto *object =
        clang::dyn_cast<clang::TemplateParamObjectDecl>(expr->getDecl());
    if (object && !AsLambdaClass(object->getType())) {
      if (auto *var = GetVariable(object)) {
        expr->setDecl(var);
      }
    }
    return true;
  }

private:
  clang::VarDecl *GetVariable(const clang::TemplateParamObjectDecl *object) {
    auto [it, is_new] = objects_.try_emplace(object, nullptr);
    if (!is_new) {
      return it->second;
    }
    auto &sources = ctx_.getSourceManager();
    auto loc = sources.getLocForStartOfFile(sources.getMainFileID());
    auto type = object->getType();
    auto *init = ConstantBuilder(ctx_, loc).Make(object->getValue(), type);
    if (!init) {
      return nullptr;
    }
    auto *var = clang::VarDecl::Create(
        ctx_, ctx_.getTranslationUnitDecl(), loc, loc,
        &ctx_.Idents.get(
            std::format("{}{}", kTemplateObjectPrefix, vars_.size())),
        type, ctx_.getTrivialTypeSourceInfo(type, loc), clang::SC_Static);
    var->setInit(init);
    var->setConstexpr(true);
    var->setReferenced();
    var->markUsed(ctx_);
    vars_.push_back(var);
    return objects_[object] = var;
  }

  clang::ASTContext &ctx_;
  llvm::DenseMap<const clang::TemplateParamObjectDecl *, clang::VarDecl *>
      objects_;
  std::vector<clang::VarDecl *> vars_;
};
} // namespace

clang::Expr *MakeConstantExpr(clang::ASTContext &ctx, clang::SourceLocation loc,
                              const clang::APValue &value,
                              clang::QualType type) {
  return ConstantBuilder(ctx, loc).Make(value, type);
}

void NameTemplateObjects(clang::ASTContext &ctx) {
  if (ctx.getLangOpts().CPlusPlus20) {
    ObjectVisitor(ctx).Run();
  }
}
} // namespace cpp2rust
