// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/storage_layout.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/ExternalASTSource.h>

#include <algorithm>

#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
using BaseOffsets =
    llvm::DenseMap<const clang::CXXRecordDecl *, clang::CharUnits>;

class StorageLayout : public clang::ExternalASTSource {
public:
  // The bases are where the ABI has them, as only the size is used.
  bool layoutRecordType(
      const clang::RecordDecl *record, uint64_t &size, uint64_t &alignment,
      llvm::DenseMap<const clang::FieldDecl *, uint64_t> &field_offsets,
      BaseOffsets &, BaseOffsets &) override {
    auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record);
    if (!cxx || cxx->isDependentType() || cxx->isInvalidDecl() ||
        !HasStorageOfVirtualBases(cxx)) {
      return false;
    }
    auto &ctx = cxx->getASTContext();
    uint64_t pointer = ctx.getTypeSize(ctx.VoidPtrTy);
    size = cxx->isPolymorphic() ? pointer : 0;
    alignment = std::max<uint64_t>(pointer, cxx->getMaxAlignment());
    auto add = [&](uint64_t part_size, uint64_t part_alignment) {
      auto offset = llvm::alignTo(size, part_alignment);
      alignment = std::max(alignment, part_alignment);
      size = offset + part_size;
      return offset;
    };
    for (const auto &base : cxx->vbases()) {
      add(pointer, pointer);
      // As VirtualBaseUnsafe.
      add(ctx.getTypeSize(base.getType()),
          std::max<uint64_t>(pointer, ctx.getTypeAlign(base.getType())));
      add(3 * pointer, pointer);
    }
    for (const auto &base : cxx->bases()) {
      if (!base.isVirtual()) {
        add(ctx.getTypeSize(base.getType()), ctx.getTypeAlign(base.getType()));
      }
    }
    for (const auto *field : cxx->fields()) {
      auto type = field->getType();
      bool flexible = type->isIncompleteArrayType();
      field_offsets[field] =
          add(flexible ? 0 : ctx.getTypeSize(type),
              field->getMaxAlignment() != 0
                  ? std::max<uint64_t>(field->getMaxAlignment(),
                                       ctx.getTypeAlign(type))
                  : ctx.getTypeAlign(type));
    }
    size = llvm::alignTo(size, alignment);
    return true;
  }
};
} // namespace

void SetStorageLayout(clang::ASTContext &ctx) {
  ctx.setExternalSource(llvm::makeIntrusiveRefCnt<StorageLayout>());
}
} // namespace cpp2rust
