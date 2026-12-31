// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_IMMINTRIN_H
#define CPP2RUST_LIBRARY_IMMINTRIN_H

#include <sys/random.h>

#define _rdrand16_step __clang_rdrand16_step
#define _rdrand32_step __clang_rdrand32_step
#define _rdrand64_step __clang_rdrand64_step
#define _loadbe_i16 __clang_loadbe_i16
#define _storebe_i16 __clang_storebe_i16
#define _loadbe_i32 __clang_loadbe_i32
#define _storebe_i32 __clang_storebe_i32
#define _loadbe_i64 __clang_loadbe_i64
#define _storebe_i64 __clang_storebe_i64

#include_next <immintrin.h>

#undef _rdrand16_step
#undef _rdrand32_step
#undef _rdrand64_step
#undef _loadbe_i16
#undef _storebe_i16
#undef _loadbe_i32
#undef _storebe_i32
#undef _loadbe_i64
#undef _storebe_i64

#pragma GCC system_header

# 35 "immintrin.h"
static inline int _rdrand16_step(unsigned short *p) {
  return getrandom(p, sizeof *p, 0) == sizeof *p;
}

static inline int _rdrand32_step(unsigned int *p) {
  return getrandom(p, sizeof *p, 0) == sizeof *p;
}

static inline int _rdrand64_step(unsigned long long *p) {
  return getrandom(p, sizeof *p, 0) == sizeof *p;
}

static inline short _loadbe_i16(const void *p) {
  unsigned short value;
  __builtin_memcpy(&value, p, sizeof value);
  return (short)__builtin_bswap16(value);
}

static inline void _storebe_i16(void *p, short value) {
  unsigned short swapped = __builtin_bswap16((unsigned short)value);
  __builtin_memcpy(p, &swapped, sizeof swapped);
}

static inline int _loadbe_i32(const void *p) {
  unsigned int value;
  __builtin_memcpy(&value, p, sizeof value);
  return (int)__builtin_bswap32(value);
}

static inline void _storebe_i32(void *p, int value) {
  unsigned int swapped = __builtin_bswap32((unsigned int)value);
  __builtin_memcpy(p, &swapped, sizeof swapped);
}

static inline long long _loadbe_i64(const void *p) {
  unsigned long long value;
  __builtin_memcpy(&value, p, sizeof value);
  return (long long)__builtin_bswap64(value);
}

static inline void _storebe_i64(void *p, long long value) {
  unsigned long long swapped = __builtin_bswap64((unsigned long long)value);
  __builtin_memcpy(p, &swapped, sizeof swapped);
}

#endif
