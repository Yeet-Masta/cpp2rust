// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The new and delete expressions whose allocation functions are defined in the
// program, and new[] in memory that exists.

#include <clang/AST/ExprCXX.h>

#include <format>

#include "converter/allocation.h"
#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/exceptions.h"

namespace cpp2rust {
bool Converter::ConvertReplacedAllocation(clang::CallExpr *expr) {
  auto *function = expr->getDirectCallee();
  if (!function || !function->isReplaceableGlobalAllocationFunction()) {
    return false;
  }
  auto *resolved = ResolveAllocationFunction(function);
  if (resolved == function || !IsReplacedAllocationFunction(resolved)) {
    return false;
  }
  // The ones that are called last have the first parameters.
  llvm::ArrayRef<clang::Expr *> args(expr->getArgs(), expr->getNumArgs());
  Convert(MakeCall(ctx_, resolved, args.take_front(resolved->getNumParams())));
  return true;
}

std::string
Converter::ConvertAllocationCall(clang::FunctionDecl *function,
                                 const AllocationArgs &args,
                                 llvm::ArrayRef<clang::Expr *> placement) {
  std::vector<clang::Expr *> exprs;
  std::vector<clang::OpaqueValueExpr *> values;
  auto loc = function->getLocation();
  auto add = [&](clang::QualType type, const std::string &value) {
    auto *expr =
        new (ctx_) clang::OpaqueValueExpr(loc, type, clang::VK_PRValue);
    opaque_values_[expr] = value;
    values.push_back(expr);
    exprs.push_back(expr);
  };
  bool is_destroying = function->isDestroyingOperatorDelete();
  bool has_size = args.size.empty();
  bool has_alignment = args.alignment.empty();
  // Programs may declare the parameters with the type that size_t has.
  auto add_size = [&](clang::QualType type, const std::string &value) {
    auto size = GetUnboxedTypeAsString(type);
    add(type,
        size == "usize" ? value : std::format("(({}) as {})", value, size));
  };
  for (auto *param : function->parameters()) {
    auto type = param->getType();
    if (exprs.empty() && !is_destroying && type->isIntegerType()) {
      add_size(type, args.first);
    } else if (exprs.empty()) {
      add(type, is_destroying ? args.object : args.first);
    } else if (is_destroying && type->isRecordType()) {
      auto *tag = type->getAsCXXRecordDecl();
      auto ctor = llvm::find_if(tag->ctors(), [](const auto *ctor) {
        return ctor->isDefaultConstructor();
      });
      exprs.push_back(MakeDefaultConstructExpr(ctx_, tag, *ctor));
    } else if (!has_size && type->isIntegerType() && !type->isEnumeralType()) {
      add_size(type, args.size);
      has_size = true;
    } else if (!has_alignment && type->isEnumeralType()) {
      add(type, args.alignment);
      has_size = has_alignment = true;
    } else {
      break;
    }
  }
  exprs.insert(exprs.end(), placement.begin(), placement.end());
  if (!function->isVariadic()) {
    // The default operator new that is called in the end may have no
    // std::nothrow_t.
    exprs.resize(std::min<size_t>(exprs.size(), function->getNumParams()));
  }
  auto str = ConvertFreshRValue(MakeCall(ctx_, function, exprs));
  for (auto *value : values) {
    opaque_values_.erase(value);
  }
  return str;
}

std::string Converter::OffsetMemory(std::string_view memory,
                                    int64_t bytes) const {
  return bytes == 0 ? std::string(memory)
                    : std::format("{}.byte_offset({})", memory, bytes);
}

std::string Converter::CastMemory(std::string_view memory,
                                  clang::QualType type) {
  return std::format("({} as *mut {})", memory, GetUnboxedTypeAsString(type));
}

std::string Converter::ConvertToMemory(std::string_view pointer) const {
  return std::format("({} as *mut ::libc::c_void)", pointer);
}

// The initializer of each element that a new expression gives none, or null if
// it has none.
static clang::Expr *GetElementInit(clang::ASTContext &ctx, clang::Expr *init,
                                   clang::QualType element) {
  if (auto *list = clang::dyn_cast_or_null<clang::InitListExpr>(init)) {
    return list->hasArrayFiller() ? list->getArrayFiller()
                                  : new (ctx)
                                        clang::ImplicitValueInitExpr(element);
  }
  if (!init) {
    return nullptr;
  }
  auto *construct =
      clang::dyn_cast<clang::CXXConstructExpr>(init->IgnoreImplicit());
  if (construct && !construct->getConstructor()->isTrivial()) {
    return MakeDefaultConstructExpr(ctx, element->getAsCXXRecordDecl(),
                                    construct->getConstructor());
  }
  if (construct && !construct->requiresZeroInitialization()) {
    return nullptr;
  }
  return new (ctx) clang::ImplicitValueInitExpr(element);
}

// Initializes the __n objects, each of some elements, that __first points to.
void Converter::InitializeElements(clang::Expr *init, clang::QualType element,
                                   int64_t elements_per_object,
                                   clang::QualType rows) {
  auto *each = GetElementInit(ctx_, init, element);
  auto get_element = [&](std::string_view index) {
    return rows.isNull()
               ? std::format("__first.clone().offset({} as isize)", index)
               : GetElementOfRows("__arrays", rows, index);
  };
  bool guarded = EmitElementsGuard(
      element, rows.isNull() ? "__first.clone()" : "__arrays.clone()",
      rows.isNull() ? std::string() : GetElementOfRows("__first", rows, "__i"));
  auto build = [&](clang::Expr *value, std::string_view index) {
    PushBrace element_block(*this);
    StrCat(std::format("let __p = {};", get_element(index)));
    ConvertFullExpression([&] {
      BuildOrWriteIntoStorage(element, value, GetReturnSlotReceiver("__p"));
    });
    StrCat(token::kSemiColon);
    if (guarded) {
      StrCat("_elements.constructed();");
    }
  };
  size_t given = 0;
  if (auto *list = clang::dyn_cast<clang::InitListExpr>(init)) {
    for (auto *value : list->inits()) {
      build(value, std::to_string(given++));
    }
  }
  StrCat(elements_per_object == 1 ? std::format("for __i in {}..__n", given)
                                  : std::format("for __i in {}..__n * {}",
                                                given, elements_per_object));
  build(each, "__i");
}

// The elements of the array are arrays of objects with constructors.
bool Converter::ConvertNewOfArrays(clang::CXXNewExpr *expr) {
  auto type = expr->getAllocatedType().getUnqualifiedType();
  auto *init = expr->getInitializer();
  auto length = expr->getArraySize();
  if (!expr->isArray() || !type->isArrayType() || !length || !*length ||
      !init || expr->isTypeDependent()) {
    return false;
  }
  auto element = ctx_.getBaseElementType(type).getUnqualifiedType();
  auto *record = element->getAsCXXRecordDecl();
  auto *construct =
      clang::dyn_cast<clang::CXXConstructExpr>(init->IgnoreImplicit());
  if (!record || !IsUserDefinedDecl(record) || !construct ||
      construct->getConstructor()->isTrivial()) {
    return false;
  }
  PushBrace block(*this);
  StrCat(std::format("let __n = ({}) as usize;", ToString(*length)),
         std::format("let __arrays = {};", AllocateElements(type)));
  InitializeElements(
      init, element,
      ctx_.getConstantArrayElementCount(ctx_.getAsConstantArrayType(type)),
      type);
  StrCat("__arrays");
  MarkFresh();
  return true;
}

// The element with the index among all of those in the arrays of type `row`
// that `rows` points to.
std::string Converter::GetElementOfRows(std::string_view rows,
                                        clang::QualType row,
                                        std::string_view index) {
  return std::format(
      "{}.cast::<{}>().add({})", rows,
      GetUnboxedTypeAsString(ctx_.getBaseElementType(row).getUnqualifiedType()),
      index);
}

// The array may have more elements than the list.
bool Converter::ConvertNewOfList(clang::CXXNewExpr *expr) {
  if (ConvertNewOfArrays(expr)) {
    return true;
  }
  auto *list = clang::dyn_cast_or_null<clang::InitListExpr>(
      expr->isArray() ? GetNewInitializer(ctx_, expr) : nullptr);
  auto length = expr->getArraySize();
  if (!list || !length || !*length || expr->isTypeDependent()) {
    return false;
  }
  auto constant = (*length)->getIntegerConstantExpr(ctx_);
  auto given = ctx_.getAsConstantArrayType(list->getType())->getZExtSize();
  if (constant && constant->getZExtValue() == given) {
    return false;
  }
  auto type = expr->getAllocatedType().getUnqualifiedType();
  PushBrace block(*this);
  StrCat(std::format("let __n = ({}) as usize;", ToString(*length)),
         std::format("let __first = {};", AllocateElements(type)));
  if (given != 0) {
    StrCat(std::format("assert!(__n >= {});", given));
  }
  InitializeElements(list, type, 1);
  StrCat("__first");
  MarkFresh();
  return true;
}

std::string Converter::AllocateElements(clang::QualType type) {
  auto name = GetUnboxedTypeAsString(type);
  auto elements = std::format(
      "Box::leak((0..__n).map(|_| <{0} as ZeroInitialization>::zero_init())"
      ".collect::<Box<[{0}]>>())",
      name);
  return TypeNeedsDestruction(type)
             ? std::format("libcc2rs::leak_array({})", elements)
             : elements + ".as_mut_ptr()";
}

bool Converter::ConvertOwnNew(clang::CXXNewExpr *expr) {
  // A Box is aligned as its type is.
  if (!UsesOwnAllocation(expr) &&
      !(EmitsReprCForRecords() && GetRequestedAlignment(expr))) {
    return false;
  }
  auto type = expr->getAllocatedType().getUnqualifiedType();
  auto *init = GetNewInitializer(ctx_, expr);
  auto size = ctx_.getTypeSizeInChars(type).getQuantity();
  auto alignment = ctx_.getTypeAlignInChars(type).getQuantity();
  uint64_t cookie = 0;
  AllocationArgs args;
  args.first = std::format("{}_usize", size);
  if (expr->passAlignment()) {
    args.alignment = std::format("{}_usize", alignment);
  }
  PushBrace block(*this);
  if (expr->isArray()) {
    cookie = GetArrayCookieSize(ctx_, type, expr->getOperatorNew(),
                                expr->doesUsualArrayDeleteWantSize());
    auto count = expr->getArraySize();
    StrCat(std::format(
        "let __n = ({}) as usize;",
        count && *count
            ? ToString(*count)
            : std::to_string(ctx_.getAsConstantArrayType(init->getType())
                                 ->getZExtSize())));
    // As many bytes as no function can allocate if it overflows.
    bool constant = !count || !*count || (*count)->isEvaluatable(ctx_);
    args.first =
        constant
            ? std::format("(__n * {}{})", size,
                          cookie ? std::format(" + {}", cookie) : "")
            : std::format("__n.saturating_mul({}){}", size,
                          cookie ? std::format(".saturating_add({})", cookie)
                                 : "");
  }
  std::vector<clang::Expr *> placement(expr->placement_arguments().begin(),
                                       expr->placement_arguments().end());
  StrCat(std::format("let __m = {};",
                     IsPlacementNew(expr)
                         ? ConvertFreshRValue(placement[0])
                         : ConvertAllocationCall(ResolveAllocationFunction(
                                                     expr->getOperatorNew()),
                                                 args, placement)));
  bool null_check = expr->shouldNullCheckAllocation();
  if (null_check) {
    StrCat("if __m.is_null()");
    {
      PushBrace null_block(*this);
      StrCat(CastMemory("__m", type));
    }
    StrCat(keyword::kElse);
  }
  std::optional<PushBrace> not_null;
  if (null_check) {
    not_null.emplace(*this);
  }
  // The memory is released if a constructor throws.
  if (auto *function = expr->getOperatorDelete();
      function && init && CatchesExceptions() && !IsPlacementNew(expr) &&
      llvm::none_of(placement, [&](const clang::Expr *arg) {
        return arg->HasSideEffects(ctx_);
      })) {
    AllocationArgs delete_args = args;
    delete_args.size = args.first;
    delete_args.first = "__m.clone()";
    if (expr->getNumPlacementArgs() != 0) {
      delete_args.size.clear();
    }
    StrCat(
        std::format("let _unwind = ::libcc2rs::UnwindGuard::new({{ let __m = "
                    "__m.clone(); move || {{ {}; }} }});",
                    ConvertAllocationCall(ResolveAllocationFunction(function),
                                          delete_args, placement)));
  }
  if (cookie != 0) {
    StrCat(std::format(
        "({}).write(__n);",
        CastMemory(OffsetMemory("__m", cookie - 8), ctx_.getSizeType())));
  }
  auto memory = OffsetMemory("__m", cookie);
  if (!expr->isArray()) {
    StrCat(std::format("let __p = {};", CastMemory(memory, type)));
    if (init) {
      ScopedValue borrows(gives_back_borrows_, CopiesBorrowedObject(init));
      ConvertInFullExpression([&] {
        BuildOrWriteIntoStorage(type, init, GetReturnSlotReceiver("__p"));
      });
      StrCat(token::kSemiColon);
    }
    StrCat("__p");
    MarkFresh();
    return true;
  }
  // The elements of arrays are initialized one by one, except those in a list.
  auto element = clang::isa_and_nonnull<clang::InitListExpr>(init)
                     ? type
                     : ctx_.getBaseElementType(type).getUnqualifiedType();
  if (GetElementInit(ctx_, init, element)) {
    StrCat(std::format("let __first = {};", CastMemory(memory, element)));
    InitializeElements(
        init, element,
        size / std::max<int64_t>(
                   1, ctx_.getTypeSizeInChars(element).getQuantity()));
  }
  StrCat(CastMemory(memory, type));
  MarkFresh();
  return true;
}

// Destroys and deallocates the object that __p points to.
std::string Converter::ConvertOwnDeletion(clang::QualType type,
                                          clang::FunctionDecl *function) {
  AllocationArgs args;
  args.object = "__p.clone()";
  args.first = ConvertToMemory("__p");
  args.size =
      std::format("{}_usize", ctx_.getTypeSizeInChars(type).getQuantity());
  args.alignment =
      std::format("{}_usize", ctx_.getTypeAlignInChars(type).getQuantity());
  std::string out;
  if (!function->isDestroyingOperatorDelete() && TypeNeedsDestruction(type)) {
    out = DestroyElement("__p", "0") + ';';
  }
  return out + ConvertAllocationCall(function, args, {}) + ';';
}

bool Converter::ConvertOwnDelete(clang::CXXDeleteExpr *expr) {
  if (!UsesOwnAllocation(expr)) {
    return false;
  }
  auto type = expr->getDestroyedType().getUnqualifiedType();
  auto *function = ResolveAllocationFunction(expr->getOperatorDelete());
  PushBrace block(*this);
  StrCat(std::format("let __p = {};", ConvertFreshRValue(expr->getArgument())),
         "if !__p.is_null()");
  PushBrace not_null(*this);
  if (expr->getDestroyedType().isConstQualified()) {
    StrCat(
        std::format("let __p = {};", CastMemory(ConvertToMemory("__p"), type)));
  }
  if (!expr->isArrayForm()) {
    StrCat(ConvertOwnDeletion(type, function));
    return true;
  }
  auto cookie = GetArrayCookieSize(ctx_, type, nullptr,
                                   expr->doesUsualArrayDeleteWantSize());
  auto size = ctx_.getTypeSizeInChars(type).getQuantity();
  StrCat(std::format("let __m = {};", ConvertToMemory("__p")));
  AllocationArgs args;
  args.first = "__m";
  args.alignment =
      std::format("{}_usize", ctx_.getTypeAlignInChars(type).getQuantity());
  if (cookie != 0) {
    StrCat(std::format("let __m = {};",
                       OffsetMemory("__m", -static_cast<int64_t>(cookie))));
    StrCat(std::format(
        "let __n = ({}).read();",
        CastMemory(OffsetMemory("__m", cookie - 8), ctx_.getSizeType())));
    auto element = ctx_.getBaseElementType(type);
    if (TypeNeedsDestruction(element)) {
      StrCat(std::format("let __first = {};",
                         CastMemory(OffsetMemory("__m", cookie), element)));
      StrCat(std::format(
          "for __i in (0..__n * {}).rev() {{ {} }}",
          size / std::max<int64_t>(
                     1, ctx_.getTypeSizeInChars(element).getQuantity()),
          DestroyElement("__first", "__i")));
    }
    args.size = std::format("(__n * {} + {})", size, cookie);
  }
  StrCat(ConvertAllocationCall(function, args, {}), token::kSemiColon);
  return true;
}
} // namespace cpp2rust
