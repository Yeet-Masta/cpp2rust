// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/RecordLayout.h>

#include <format>
#include <string>
#include <vector>

#include "converter/converter.h"
#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
// Adds the bits of each byte that are part of the value of an object at offset.
void AddValueBits(const clang::ASTContext &ctx, clang::QualType type,
                  uint64_t offset, std::vector<uint8_t> &bits) {
  if (auto *array = ctx.getAsConstantArrayType(type)) {
    auto element = array->getElementType();
    auto size = ctx.getTypeSizeInChars(element).getQuantity();
    for (uint64_t i = 0; i < array->getSize().getZExtValue(); ++i) {
      AddValueBits(ctx, element, offset + i * size, bits);
    }
    return;
  }
  auto *record = type->getAsRecordDecl();
  if (!record) {
    auto size = ctx.getTypeSizeInChars(type).getQuantity();
    if (type->isSpecificBuiltinType(clang::BuiltinType::LongDouble)) {
      // Those of the extended precision format of x86.
      size = std::min<int64_t>(size, 10);
    }
    std::fill_n(bits.begin() + offset, size, 0xff);
    return;
  }
  const auto &layout = ctx.getASTRecordLayout(record);
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record)) {
    if (layout.hasOwnVFPtr()) {
      AddValueBits(ctx, ctx.VoidPtrTy, offset, bits);
    }
    for (const auto &base : cxx->bases()) {
      auto *decl = base.getType()->getAsCXXRecordDecl();
      if (!decl->isEmpty()) {
        auto base_offset = base.isVirtual() ? layout.getVBaseClassOffset(decl)
                                            : layout.getBaseClassOffset(decl);
        AddValueBits(ctx, base.getType(), offset + base_offset.getQuantity(),
                     bits);
      }
    }
  }
  for (auto *field : record->fields()) {
    auto field_offset = layout.getFieldOffset(field->getFieldIndex());
    if (field->isBitField()) {
      for (uint64_t i = 0;
           !field->isUnnamedBitField() && i < field->getBitWidthValue(); ++i) {
        auto bit = field_offset + i;
        bits[offset + bit / 8] |= 1 << bit % 8;
      }
    } else if (auto *empty = field->getType()->getAsCXXRecordDecl();
               !empty || !empty->isEmpty()) {
      AddValueBits(ctx, field->getType(), offset + field_offset / 8, bits);
    }
  }
}
} // namespace

// In the safe model, the padding of an object always reads as zero.
void Converter::ConvertClearPadding(clang::Expr *pointer) {
  auto type = pointer->getType()->getPointeeType();
  std::string writes;
  if (*keyword_unsafe_) {
    std::vector<uint8_t> bits(ctx_.getTypeSizeInChars(type).getQuantity());
    AddValueBits(ctx_, type, 0, bits);
    for (size_t i = 0; i < bits.size();) {
      size_t end = i;
      while (end < bits.size() && bits[end] == 0) {
        ++end;
      }
      if (end != i) {
        writes += std::format("__p.add({}).write_bytes(0, {});", i, end - i);
        i = end;
        continue;
      }
      if (bits[i] != 0xff) {
        writes += std::format("*__p.add({}) &= {};", i, bits[i]);
      }
      ++i;
    }
  }
  auto value = ConvertFreshRValue(pointer);
  EmitFresh(writes.empty() ? std::format("{{ let _ = {}; }}", value)
                           : std::format("{{ let __p = {} as *mut u8; {} }}",
                                         value, writes));
}
} // namespace cpp2rust
