// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The atomic operations of C, the builtins of GNU C, and the accesses of
// volatile objects.

#include <clang/AST/Expr.h>
#include <clang/Basic/Builtins.h>

#include <format>
#include <string>

#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/models/boxed_vars.h"

namespace cpp2rust {
namespace {
// The operation of a name like __atomic_fetch_add or __sync_add_and_fetch.
struct AtomicOperation {
  llvm::StringRef op;
  bool returns_new;
};

std::optional<AtomicOperation> ParseUpdate(llvm::StringRef name) {
  if (name.consume_front("fetch_and_") || name.consume_front("fetch_")) {
    return AtomicOperation{name, false};
  }
  if (name.consume_back("_and_fetch") || name.consume_back("_fetch")) {
    return AtomicOperation{name, true};
  }
  return std::nullopt;
}

llvm::StringRef GetAtomicName(const clang::AtomicExpr *expr) {
  switch (expr->getOp()) {
#define BUILTIN(ID, TYPE, ATTRS)
#define ATOMIC_BUILTIN(ID, TYPE, ATTRS)                                        \
  case clang::AtomicExpr::AO##ID:                                              \
    return #ID;
#include <clang/Basic/Builtins.inc>
  }
  return {};
}
} // namespace

clang::QualType GetAtomicValueType(clang::QualType type) {
  if (auto *atomic = type->getAs<clang::AtomicType>()) {
    return atomic->getValueType();
  }
  return type;
}

bool IsVolatileScalar(clang::QualType type) {
  return type.isVolatileQualified() && type->isScalarType() &&
         !type->isMemberPointerType();
}

bool Converter::VisitAtomicType(clang::AtomicType *type) {
  Convert(type->getValueType());
  return false;
}

std::string Converter::GetAtomicFunction(std::string_view name) const {
  return std::format("::libcc2rs::atomic_{}{}", name,
                     *keyword_unsafe_ ? "_unsafe" : "");
}

std::string Converter::GetAccessFunction(std::string_view name,
                                         clang::QualType type) const {
  return type->isAtomicType()
             ? GetAtomicFunction(name)
             : std::format("::libcc2rs::volatile_{}_unsafe", name);
}

bool Converter::IsVolatileObject(const clang::Expr *expr) const {
  return IsVolatileScalar(expr->getType()) && !expr->getSourceBitField() &&
         !IsUnalignedField(expr);
}

bool Converter::MayBeAccessedByHandler(const clang::Expr *expr) {
  while (true) {
    expr = expr->IgnoreParenImpCasts();
    if (auto *member = clang::dyn_cast<clang::MemberExpr>(expr);
        member && !member->isArrow()) {
      expr = member->getBase();
    } else if (auto *element = clang::dyn_cast<clang::ArraySubscriptExpr>(expr);
               element && element->getBase()
                              ->IgnoreParenImpCasts()
                              ->getType()
                              ->isArrayType()) {
      expr = element->getBase();
    } else {
      break;
    }
  }
  auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr);
  auto *var = ref ? clang::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
  return !var || !var->hasLocalStorage() || var->getType()->isReferenceType() ||
         MayBePointedTo(var);
}

bool Converter::IsConstantValue(const clang::Expr *expr) const {
  return !expr->isValueDependent() && expr->isEvaluatable(ctx_);
}

bool Converter::IsSpecialAccess(const clang::Expr *expr) const {
  // There are no pointers to all volatile objects in the refcount model, which
  // only prevents optimizations of the values that are read and written.
  return expr->getType()->isAtomicType() ||
         (*keyword_unsafe_ && IsVolatileObject(expr));
}

std::string Converter::ConvertAtomicPointer(clang::Expr *expr, bool is_object) {
  auto str = is_object ? ConvertFreshObject(expr) : ConvertFreshPointer(expr);
  auto type = is_object ? expr->getType() : expr->getType()->getPointeeType();
  if (*keyword_unsafe_ && type.isConstQualified()) {
    str = std::format(
        "({} as *const {}).cast_mut()", str,
        GetUnboxedTypeAsString(GetAtomicValueType(type).getUnqualifiedType()));
  }
  return str;
}

std::string Converter::ConvertAtomicOperand(clang::Expr *expr,
                                            clang::QualType type) {
  bool borrows;
  std::string str;
  {
    ScopedValue scope(borrows_, false);
    str = type.isNull() ? ConvertFreshRValue(expr)
                        : ConvertFreshRValue(expr, type);
    borrows = borrows_;
  }
  // The borrows would last until the operation, which may write the object.
  return borrows ? std::format("{{ {} }}", str) : str;
}

void Converter::EmitAtomicUpdate(std::string_view ptr, clang::QualType type,
                                 std::string_view operand,
                                 std::string_view value, bool returns_new,
                                 std::string_view function) {
  StrCat(std::format("{{ let __p = {}; ", ptr));
  if (!operand.empty()) {
    StrCat(std::format("let __a = {}; ", operand));
  }
  StrCat(std::format("{}(__p, |__v: {}| {})",
                     function.empty() ? GetAtomicFunction("update") : function,
                     GetUnboxedTypeAsString(type.getUnqualifiedType()), value));
  if (isVoid()) {
    StrCat("; }");
  } else {
    StrCat(returns_new ? ".1 }" : ".0 }");
  }
  MarkFresh();
}

std::string Converter::GetAtomicUpdate(llvm::StringRef op, clang::QualType type,
                                       bool scaled) {
  if (type->isPointerType()) {
    // GNU C counts in bytes, and C11 in objects.
    auto size =
        scaled ? 1
               : ctx_.getTypeSizeInChars(type->getPointeeType()).getQuantity();
    return std::format("__v.offset({}(__a as isize) / {})",
                       op == "sub" ? "-" : "", size);
  }
  if (op == "add" || op == "sub") {
    if (type->isFloatingType()) {
      return std::format("__v {} __a", op == "add" ? "+" : "-");
    }
    return std::format("__v.wrapping_{}(__a)", op.str());
  }
  if (op == "max" || op == "min") {
    return std::format("__v.{}(__a)", op.str());
  }
  return op == "and"    ? "__v & __a"
         : op == "or"   ? "__v | __a"
         : op == "xor"  ? "__v ^ __a"
         : op == "nand" ? "!(__v & __a)"
                        : "";
}

void Converter::EmitAtomicCompareExchange(std::string_view ptr,
                                          std::string_view expected,
                                          std::string_view desired,
                                          clang::QualType type) {
  StrCat(std::format("{}({}, {}, {}", GetAtomicFunction("compare_exchange"),
                     ptr, expected, desired));
  if (!*keyword_unsafe_) {
    StrCat(type->isRecordType() ? ", ::libcc2rs::atomic_same_bytes"
                                : ", |__a, __b| __a == __b");
  }
  StrCat(')');
  MarkFresh();
}

void Converter::ConvertAtomicAssignment(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto type = GetAtomicValueType(lhs->getType()).getUnqualifiedType();
  auto ptr = ConvertAtomicPointer(lhs, /*is_object=*/true);
  auto *compound = clang::dyn_cast<clang::CompoundAssignOperator>(expr);
  if (!compound) {
    auto value = ConvertAtomicOperand(expr->getRHS(), type);
    auto store = GetAccessFunction("store", lhs->getType());
    if (!isVoid()) {
      StrCat(std::format("{{ let __a = {}; {}({}, __a.clone()); __a }}", value,
                         store, ptr));
    } else if (MayHaveSideEffects(ctx_, lhs) ||
               MayHaveSideEffects(ctx_, expr->getRHS())) {
      StrCat(std::format("{{ let __a = {}; {}({}, __a) }}", value, store, ptr));
    } else {
      StrCat(std::format("{}({}, {})", store, ptr, value));
    }
    MarkFresh();
    return;
  }
  auto *object = new (ctx_)
      clang::OpaqueValueExpr(lhs->getExprLoc(), type, clang::VK_LValue);
  auto *update = clang::CompoundAssignOperator::Create(
      ctx_, object, compound->getRHS(), compound->getOpcode(), type,
      clang::VK_PRValue, clang::OK_Ordinary, compound->getOperatorLoc(),
      compound->getFPFeatures(),
      GetAtomicValueType(compound->getComputationLHSType()),
      GetAtomicValueType(compound->getComputationResultType()));
  auto operand = ConvertAtomicOperand(compound->getRHS());
  EmitAtomicUpdate(
      ptr, type, operand, ConvertCompoundAssignValue(update, "__v", "__a"),
      /*returns_new=*/true, GetAccessFunction("update", lhs->getType()));
}

bool Converter::ConvertAtomicIncAndDec(clang::UnaryOperator *expr) {
  auto *lhs = expr->getSubExpr();
  // The reference that the operator gives in C++ is to the object.
  if (!expr->isIncrementDecrementOp() || !IsSpecialAccess(lhs) ||
      (!lhs->getType()->isAtomicType() && (isAddrOf() || isLValue()))) {
    return false;
  }
  auto type = GetAtomicValueType(lhs->getType()).getUnqualifiedType();
  std::string one = type->isPointerType()
                        ? "1_isize"
                        : std::format("1 as {}", GetUnboxedTypeAsString(type));
  EmitAtomicUpdate(ConvertAtomicPointer(lhs, /*is_object=*/true), type, one,
                   type->isBooleanType()
                       ? (expr->isIncrementOp() ? "true" : "!__v")
                       : GetAtomicUpdate(expr->isIncrementOp() ? "add" : "sub",
                                         type, /*scaled=*/true),
                   expr->isPrefix(),
                   GetAccessFunction("update", lhs->getType()));
  return true;
}

bool Converter::VisitAtomicExpr(clang::AtomicExpr *expr) {
  auto name = GetAtomicName(expr);
  bool c11 = name.consume_front("__c11_atomic_");
  if (!c11 && !name.consume_front("__atomic_")) {
    ReportUnsupported("this atomic operation");
  }
  auto type = expr->getValueType();
  // The generic functions of GNU C take pointers to the values.
  bool by_pointer = !c11 && (name == "load" || name == "store" ||
                             name == "exchange" || name == "compare_exchange");
  // A copy of a struct in Rust doesn't have the bytes between its fields, which
  // compare_exchange compares.
  auto bytes = by_pointer && *keyword_unsafe_ && type->isRecordType()
                   ? std::format(".cast::<[::std::mem::MaybeUninit<u8>; {}]>()",
                                 ctx_.getTypeSizeInChars(type).getQuantity())
                   : std::string();
  auto pointer = [&](clang::Expr *arg) {
    auto str = ConvertFreshPointer(arg);
    return bytes.empty() ? str : std::format("({}){}", str, bytes);
  };
  auto ptr = ConvertAtomicPointer(expr->getPtr());
  if (!bytes.empty()) {
    ptr = std::format("({}){}", ptr, bytes);
  }
  auto value = [&](clang::Expr *arg) {
    if (!by_pointer) {
      return ConvertAtomicOperand(arg, type.getUnqualifiedType());
    }
    return std::format("({}).read()", pointer(arg));
  };
  auto store_result = [&](clang::Expr *result, auto emit) {
    if (!by_pointer) {
      emit();
      return;
    }
    StrCat(std::format("({}).write(", pointer(result)));
    emit();
    StrCat(')');
  };

  if (name == "init") {
    StrCat(std::format("({}).write({})", ptr, value(expr->getVal1())));
  } else if (name == "load" || name == "load_n") {
    store_result(by_pointer ? expr->getVal1() : nullptr, [&] {
      StrCat(std::format("{}({})", GetAtomicFunction("load"), ptr));
    });
  } else if (name == "store" || name == "store_n") {
    StrCat(std::format("{}({}, {})", GetAtomicFunction("store"), ptr,
                       value(expr->getVal1())));
  } else if (name == "exchange" || name == "exchange_n") {
    store_result(by_pointer ? expr->getVal2() : nullptr, [&] {
      StrCat(std::format("{}({}, {})", GetAtomicFunction("exchange"), ptr,
                         value(expr->getVal1())));
    });
  } else if (name.starts_with("compare_exchange")) {
    EmitAtomicCompareExchange(ptr, pointer(expr->getVal1()),
                              value(expr->getVal2()), type);
  } else if (name == "test_and_set") {
    StrCat(std::format("({}(({}).cast::<bool>(), true) as {})",
                       GetAtomicFunction("exchange"), ptr,
                       GetUnboxedTypeAsString(expr->getType())));
  } else if (name == "clear") {
    StrCat(std::format("{}(({}).cast::<bool>(), false)",
                       GetAtomicFunction("store"), ptr));
  } else if (auto update = ParseUpdate(name)) {
    EmitAtomicUpdate(ptr, type, ConvertAtomicOperand(expr->getVal1()),
                     GetAtomicUpdate(update->op, type, c11),
                     update->returns_new);
  } else {
    ReportUnsupported("this atomic operation");
  }
  MarkFresh();
  return false;
}

bool Converter::ConvertAtomicBuiltin(clang::CallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  if (!callee || !callee->getBuiltinID()) {
    return false;
  }
  auto name = callee->getName();
  if (name == "__atomic_thread_fence" || name == "__atomic_signal_fence" ||
      name == "__c11_atomic_thread_fence" ||
      name == "__c11_atomic_signal_fence" || name == "__sync_synchronize") {
    StrCat("::libcc2rs::atomic_fence()");
    MarkFresh();
    return true;
  }
  if (name == "__atomic_always_lock_free" || name == "__atomic_is_lock_free" ||
      name == "__c11_atomic_is_lock_free") {
    clang::Expr::EvalResult size;
    bool lock_free = expr->getArg(0)->EvaluateAsInt(size, ctx_) &&
                     size.Val.getInt().ule(8) && size.Val.getInt().isPowerOf2();
    StrCat(expr->getType()->isBooleanType() ? (lock_free ? "true" : "false")
                                            : (lock_free ? "1" : "0"));
    MarkFresh();
    return true;
  }
  if (!name.consume_front("__sync_")) {
    return false;
  }
  // The size of the object is a suffix.
  name = name.take_front(name.find_last_not_of("0123456789_") + 1);
  auto type = expr->getArg(0)->getType()->getPointeeType().getUnqualifiedType();
  auto ptr = ConvertAtomicPointer(expr->getArg(0));
  auto value = [&](unsigned i) {
    return ConvertAtomicOperand(expr->getArg(i), type);
  };
  if (name == "lock_test_and_set" || name == "swap") {
    StrCat(std::format("{}({}, {})", GetAtomicFunction("exchange"), ptr,
                       value(1)));
  } else if (name == "lock_release") {
    StrCat(std::format("{}({}, {})", GetAtomicFunction("store"), ptr,
                       GetDefaultAsString(type)));
  } else if (name == "bool_compare_and_swap" ||
             name == "val_compare_and_swap") {
    bool returns_value = name == "val_compare_and_swap";
    if (*keyword_unsafe_) {
      StrCat(std::format("{{ let mut __e = {}; ", value(1)));
    } else {
      StrCat(std::format("{{ let __e = Rc::new(RefCell::new({})); ", value(1)));
    }
    EmitAtomicCompareExchange(
        ptr, *keyword_unsafe_ ? "&mut __e" : "__e.as_pointer()", value(2),
        type);
    if (returns_value) {
      StrCat(*keyword_unsafe_ ? "; __e" : "; __e.as_pointer().read()");
    }
    StrCat('}');
  } else if (auto update = ParseUpdate(name)) {
    EmitAtomicUpdate(ptr, type, value(1),
                     GetAtomicUpdate(update->op, type, /*scaled=*/false),
                     update->returns_new);
  } else {
    ReportUnsupported("this atomic operation");
  }
  MarkFresh();
  return true;
}
} // namespace cpp2rust
