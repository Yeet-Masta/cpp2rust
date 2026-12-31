// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_MM_MALLOC_H
#define CPP2RUST_LIBRARY_MM_MALLOC_H

#include <stdlib.h>

#define _mm_malloc __clang_mm_malloc
#define _mm_free __clang_mm_free

#include_next <mm_malloc.h>

#undef _mm_malloc
#undef _mm_free

#pragma GCC system_header

# 21 "mm_malloc.h"
static inline void *_mm_malloc(size_t size, size_t align) {
  void *result = 0;
  if (align < sizeof(void *)) {
    align = sizeof(void *);
  }
  return posix_memalign(&result, align, size) ? 0 : result;
}

static inline void _mm_free(void *p) { free(p); }

#endif
