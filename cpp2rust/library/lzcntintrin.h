// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_LZCNTINTRIN_H
#define CPP2RUST_LIBRARY_LZCNTINTRIN_H

#define __lzcnt32 __clang_lzcnt32

#include_next <lzcntintrin.h>

#undef __lzcnt32

#pragma GCC system_header

# 17 "lzcntintrin.h"
static inline unsigned int __lzcnt32(unsigned int a) { return _lzcnt_u32(a); }

#endif
