// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_IA32INTRIN_H
#define CPP2RUST_LIBRARY_IA32INTRIN_H

#define __bsfd __clang_bsfd
#define __bsrd __clang_bsrd
#define __bsfq __clang_bsfq
#define __bsrq __clang_bsrq
#define __bswapd __clang_bswapd
#define __bswapq __clang_bswapq
#define __popcntd __clang_popcntd
#define __popcntq __clang_popcntq
#define _castf32_u32 __clang_castf32_u32
#define _castf64_u64 __clang_castf64_u64
#define _castu32_f32 __clang_castu32_f32
#define _castu64_f64 __clang_castu64_f64
#define __rolb __clang_rolb
#define __rorb __clang_rorb
#define __rolw __clang_rolw
#define __rorw __clang_rorw
#define __rold __clang_rold
#define __rord __clang_rord
#define __rolq __clang_rolq
#define __rorq __clang_rorq
#define __rdtscp __clang_rdtscp

#include_next <ia32intrin.h>

#undef __bsfd
#undef __bsrd
#undef __bsfq
#undef __bsrq
#undef __bswapd
#undef __bswapq
#undef __popcntd
#undef __popcntq
#undef _castf32_u32
#undef _castf64_u64
#undef _castu32_f32
#undef _castu64_f64
#undef __rolb
#undef __rorb
#undef __rolw
#undef __rorw
#undef __rold
#undef __rord
#undef __rolq
#undef __rorq
#undef __rdtscp

#pragma GCC system_header

# 57 "ia32intrin.h"
static inline int __bsfd(int a) { return __builtin_ctz((unsigned)a); }

static inline int __bsrd(int a) { return 31 - __builtin_clz((unsigned)a); }

static inline int __bsfq(long long a) {
  return __builtin_ctzll((unsigned long long)a);
}

static inline int __bsrq(long long a) {
  return 63 - __builtin_clzll((unsigned long long)a);
}

static inline int __bswapd(int a) {
  return (int)__builtin_bswap32((unsigned)a);
}

static inline long long __bswapq(long long a) {
  return (long long)__builtin_bswap64((unsigned long long)a);
}

static inline int __popcntd(unsigned a) { return __builtin_popcount(a); }

static inline long long __popcntq(unsigned long long a) {
  return __builtin_popcountll(a);
}

static inline unsigned int _castf32_u32(float a) {
  unsigned int result;
  __builtin_memcpy(&result, &a, sizeof result);
  return result;
}

static inline unsigned long long _castf64_u64(double a) {
  unsigned long long result;
  __builtin_memcpy(&result, &a, sizeof result);
  return result;
}

static inline float _castu32_f32(unsigned int a) {
  float result;
  __builtin_memcpy(&result, &a, sizeof result);
  return result;
}

static inline double _castu64_f64(unsigned long long a) {
  double result;
  __builtin_memcpy(&result, &a, sizeof result);
  return result;
}

static inline unsigned char __rolb(unsigned char a, int count) {
  return (unsigned char)(a << (count & 7) | a >> (-count & 7));
}

static inline unsigned char __rorb(unsigned char a, int count) {
  return (unsigned char)(a >> (count & 7) | a << (-count & 7));
}

static inline unsigned short __rolw(unsigned short a, int count) {
  return (unsigned short)(a << (count & 15) | a >> (-count & 15));
}

static inline unsigned short __rorw(unsigned short a, int count) {
  return (unsigned short)(a >> (count & 15) | a << (-count & 15));
}

static inline unsigned int __rold(unsigned int a, int count) {
  return (unsigned int)(a << (count & 31) | a >> (-count & 31));
}

static inline unsigned int __rord(unsigned int a, int count) {
  return (unsigned int)(a >> (count & 31) | a << (-count & 31));
}

static inline unsigned long long __rolq(unsigned long long a, int count) {
  return (unsigned long long)(a << (count & 63) | a >> (-count & 63));
}

static inline unsigned long long __rorq(unsigned long long a, int count) {
  return (unsigned long long)(a >> (count & 63) | a << (-count & 63));
}

static inline unsigned long long __rdtscp(unsigned int *id) {
  *id = 0;
  return __rdtsc();
}

#endif
