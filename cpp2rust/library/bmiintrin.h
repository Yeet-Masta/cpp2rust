// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_BMIINTRIN_H
#define CPP2RUST_LIBRARY_BMIINTRIN_H

#define __tzcnt_u16 __clang_tzcnt_u16
#define __tzcnt_u32 __clang_tzcnt_u32
#define __andn_u32 __clang_andn_u32
#define __blsi_u32 __clang_blsi_u32
#define __blsmsk_u32 __clang_blsmsk_u32
#define __blsr_u32 __clang_blsr_u32
#define __bextr_u32 __clang_bextr_u32
#define __tzcnt_u64 __clang_tzcnt_u64
#define __andn_u64 __clang_andn_u64
#define __blsi_u64 __clang_blsi_u64
#define __blsmsk_u64 __clang_blsmsk_u64
#define __blsr_u64 __clang_blsr_u64
#define __bextr_u64 __clang_bextr_u64

#include_next <bmiintrin.h>

#undef __tzcnt_u16
#undef __tzcnt_u32
#undef __andn_u32
#undef __blsi_u32
#undef __blsmsk_u32
#undef __blsr_u32
#undef __bextr_u32
#undef __tzcnt_u64
#undef __andn_u64
#undef __blsi_u64
#undef __blsmsk_u64
#undef __blsr_u64
#undef __bextr_u64

#pragma GCC system_header

# 41 "bmiintrin.h"
static inline unsigned short __tzcnt_u16(unsigned short a) {
  return a ? (unsigned short)__builtin_ctz(a) : 16;
}

static inline unsigned int __tzcnt_u32(unsigned int a) {
  return a ? (unsigned int)__builtin_ctz(a) : 32;
}

static inline unsigned int __andn_u32(unsigned int a, unsigned int b) {
  return ~a & b;
}

static inline unsigned int __blsi_u32(unsigned int a) { return a & -a; }

static inline unsigned int __blsmsk_u32(unsigned int a) { return a ^ (a - 1); }

static inline unsigned int __blsr_u32(unsigned int a) { return a & (a - 1); }

static inline unsigned int __bextr_u32(unsigned int a, unsigned int control) {
  return _bextr_u32(a, (unsigned)control & 0xff,
                    (unsigned)(control >> 8) & 0xff);
}

static inline unsigned long long __tzcnt_u64(unsigned long long a) {
  return a ? (unsigned long long)__builtin_ctzll(a) : 64;
}

static inline unsigned long long __andn_u64(unsigned long long a,
                                            unsigned long long b) {
  return ~a & b;
}

static inline unsigned long long __blsi_u64(unsigned long long a) {
  return a & -a;
}

static inline unsigned long long __blsmsk_u64(unsigned long long a) {
  return a ^ (a - 1);
}

static inline unsigned long long __blsr_u64(unsigned long long a) {
  return a & (a - 1);
}

static inline unsigned long long __bextr_u64(unsigned long long a,
                                             unsigned long long control) {
  return _bextr_u64(a, (unsigned)control & 0xff,
                    (unsigned)(control >> 8) & 0xff);
}

#endif
