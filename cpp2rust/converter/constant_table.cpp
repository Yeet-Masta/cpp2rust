// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/constant_table.h"

#include <clang/AST/APValue.h>
#include <clang/AST/ASTContext.h>
#include <clang/AST/DeclCXX.h>
#include <clang/AST/Expr.h>
#include <clang/AST/RecordLayout.h>
#include <llvm/ADT/StringExtras.h>

#include <bit>
#include <cmath>
#include <cstdint>
#include <format>
#include <vector>

#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
constexpr uint64_t kMinNumbers = 4096;

// The numbers in an object of the type, or 0 if it has anything else.
uint64_t CountNumbers(const clang::ASTContext &ctx, clang::QualType type) {
  if (type.isVolatileQualified() || type->isAtomicType()) {
    return 0;
  }
  if (auto *array = ctx.getAsConstantArrayType(type)) {
    // The type of an array in Rust doesn't have the lengths of those in it.
    auto element = array->getElementType();
    return element->isArrayType()
               ? 0
               : array->getZExtSize() * CountNumbers(ctx, element);
  }
  if (auto *record = type->getAsRecordDecl()) {
    auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record);
    if (!record->isCompleteDefinition() || record->isUnion() ||
        !IsUserDefinedDecl(record) ||
        (cxx && (!cxx->isTriviallyCopyable() || cxx->getNumBases() != 0 ||
                 cxx->isEmpty()))) {
      return 0;
    }
    uint64_t sum = 0;
    for (auto *field : record->fields()) {
      auto count = CountNumbers(ctx, field->getType());
      if (count == 0 || field->isBitField() || !field->getIdentifier()) {
        return 0;
      }
      sum += count;
    }
    return sum;
  }
  if (type->isBitIntType() || type->isNullPtrType()) {
    return 0;
  }
  bool is_float = type->isSpecificBuiltinType(clang::BuiltinType::Float) ||
                  type->isSpecificBuiltinType(clang::BuiltinType::Double);
  return is_float || type->isIntegralOrEnumerationType() ? 1 : 0;
}

std::string GetFloat(const llvm::APFloat &value, bool is_float) {
  auto bits = value.bitcastToAPInt().getZExtValue();
  if (!value.isFinite()) {
    return std::format("f{}::from_bits({:#x})", is_float ? 32 : 64, bits);
  }
  // The shortest number with this value.
  auto text =
      is_float
          ? std::format("{}", std::bit_cast<float>(static_cast<uint32_t>(bits)))
          : std::format("{}", std::bit_cast<double>(bits));
  return text.find_first_of(".e") == std::string::npos ? text + ".0" : text;
}

// Calls the function with each number in the value, its type, and its offset.
void VisitNumbers(const clang::ASTContext &ctx, const clang::APValue &value,
                  clang::QualType type, uint64_t offset,
                  const std::function<void(const clang::APValue &,
                                           clang::QualType, uint64_t)> &visit) {
  if (auto *array = ctx.getAsConstantArrayType(type)) {
    auto element = array->getElementType();
    auto size = ctx.getTypeSizeInChars(element).getQuantity();
    for (uint64_t i = 0; i < array->getZExtSize(); ++i) {
      VisitNumbers(ctx,
                   i < value.getArrayInitializedElts()
                       ? value.getArrayInitializedElt(i)
                       : value.getArrayFiller(),
                   element, offset + i * size, visit);
    }
    return;
  }
  if (auto *record = type->getAsRecordDecl()) {
    const auto &layout = ctx.getASTRecordLayout(record);
    for (auto *field : record->fields()) {
      auto index = field->getFieldIndex();
      VisitNumbers(ctx, value.getStructField(index), field->getType(),
                   offset + layout.getFieldOffset(index) / 8, visit);
    }
    return;
  }
  visit(value, type, offset);
}

std::string GetNumber(const clang::APValue &value, clang::QualType type) {
  if (value.isFloat()) {
    return GetFloat(value.getFloat(),
                    type->isSpecificBuiltinType(clang::BuiltinType::Float));
  }
  if (type->isBooleanType()) {
    return value.getInt().getBoolValue() ? "true" : "false";
  }
  return llvm::toString(value.getInt(), 10);
}

std::string GetConstant(
    const clang::ASTContext &ctx, const clang::APValue &value,
    clang::QualType type,
    const std::function<std::string(const clang::NamedDecl *)> &get_name) {
  if (auto *array = ctx.getAsConstantArrayType(type)) {
    std::string out = "[";
    for (uint64_t i = 0; i < array->getZExtSize(); ++i) {
      out += GetConstant(ctx,
                         i < value.getArrayInitializedElts()
                             ? value.getArrayInitializedElt(i)
                             : value.getArrayFiller(),
                         array->getElementType(), get_name);
      out += ", ";
    }
    return out + "]";
  }
  if (auto *record = type->getAsRecordDecl()) {
    auto out = get_name(record) + " { ";
    for (auto *field : record->fields()) {
      out += std::format(
          "{}: {}, ", get_name(field),
          GetConstant(ctx, value.getStructField(field->getFieldIndex()),
                      field->getType(), get_name));
    }
    return out + "}";
  }
  return GetNumber(value, type);
}

// Whether there is a value for each number.
bool IsComplete(const clang::ASTContext &ctx, const clang::APValue &value,
                clang::QualType type) {
  if (auto *array = ctx.getAsConstantArrayType(type)) {
    if (!value.isArray()) {
      return false;
    }
    for (unsigned i = 0; i < value.getArrayInitializedElts(); ++i) {
      if (!IsComplete(ctx, value.getArrayInitializedElt(i),
                      array->getElementType())) {
        return false;
      }
    }
    return !value.hasArrayFiller() ||
           IsComplete(ctx, value.getArrayFiller(), array->getElementType());
  }
  if (auto *record = type->getAsRecordDecl()) {
    return value.isStruct() &&
           llvm::all_of(record->fields(), [&](const auto *field) {
             return IsComplete(ctx,
                               value.getStructField(field->getFieldIndex()),
                               field->getType());
           });
  }
  return value.isInt() || value.isFloat();
}

const clang::APValue *GetValue(const clang::VarDecl *decl) {
  const auto *definition = decl->getDefinition();
  return definition ? definition->evaluateValue() : nullptr;
}
} // namespace

bool IsConstantTable(const clang::VarDecl *decl) {
  const auto *definition = decl->getDefinition();
  if (!definition || !definition->hasInit() || decl->getTLSKind() ||
      definition->getType()->isDependentType() ||
      definition->getInit()->isValueDependent()) {
    return false;
  }
  const auto &ctx = decl->getASTContext();
  auto type = definition->getType();
  auto *array = ctx.getAsConstantArrayType(type);
  // That of a string is a constant already.
  if (!array || clang::isa<clang::StringLiteral>(
                    definition->getInit()->IgnoreParenImpCasts())) {
    return false;
  }
  auto element = array->getElementType();
  if (array->getZExtSize() * CountNumbers(ctx, element) < kMinNumbers ||
      !HasConstantEvaluatedInit(ctx, definition)) {
    return false;
  }
  const auto *value = GetValue(decl);
  // One that is mostly zero is shorter as it is.
  return value && value->isArray() &&
         value->getArrayInitializedElts() >= array->getZExtSize() / 2 &&
         IsComplete(ctx, *value, type);
}

std::string GetConstantTable(
    const clang::VarDecl *decl,
    const std::function<std::string(const clang::NamedDecl *)> &get_name) {
  return GetConstant(decl->getASTContext(), *GetValue(decl),
                     decl->getDefinition()->getType(), get_name);
}

TableData GetTableData(const clang::VarDecl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &value = *GetValue(decl);
  auto type = decl->getDefinition()->getType();
  struct Number {
    const clang::APValue *value;
    clang::QualType type;
    uint64_t offset;
  };
  std::vector<Number> numbers;
  VisitNumbers(ctx, value, type, 0,
               [&](const auto &number, auto number_type, auto offset) {
                 numbers.push_back({&number, number_type, offset});
               });
  auto get_name = [&](clang::QualType number) {
    auto bits = ctx.getTypeSize(number);
    return number->isRealFloatingType() ? std::format("f{}", bits)
           : number->isSignedIntegerOrEnumerationType()
               ? std::format("i{}", bits)
               : std::format("u{}", bits);
  };
  TableData data;
  data.element = get_name(numbers[0].type);
  uint64_t size = ctx.getTypeSizeInChars(type).getQuantity();
  auto number_size = ctx.getTypeSizeInChars(numbers[0].type).getQuantity();
  bool is_uniform = numbers.size() * number_size == size &&
                    llvm::all_of(numbers, [&](const auto &number) {
                      return !number.type->isBooleanType() &&
                             get_name(number.type) == data.element;
                    });
  if (is_uniform) {
    data.size = numbers.size();
    for (const auto &number : numbers) {
      data.values += GetNumber(*number.value, number.type) + ", ";
    }
    return data;
  }
  std::vector<uint8_t> bytes(size);
  for (const auto &number : numbers) {
    auto bits = number.value->isFloat()
                    ? number.value->getFloat().bitcastToAPInt()
                    : static_cast<llvm::APInt>(number.value->getInt());
    auto width = ctx.getTypeSizeInChars(number.type).getQuantity();
    bits = bits.zextOrTrunc(width * 8);
    for (int i = 0; i < width; ++i) {
      bytes[number.offset + i] = bits.extractBitsAsZExtValue(8, i * 8);
    }
  }
  data.element = "u8";
  data.size = size;
  for (auto byte : bytes) {
    data.values += std::to_string(byte) + ", ";
  }
  return data;
}
} // namespace cpp2rust
