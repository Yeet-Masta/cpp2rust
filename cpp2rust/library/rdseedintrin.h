// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_RDSEEDINTRIN_H
#define CPP2RUST_LIBRARY_RDSEEDINTRIN_H

#include <sys/random.h>

#define _rdseed16_step __clang_rdseed16_step
#define _rdseed32_step __clang_rdseed32_step
#define _rdseed64_step __clang_rdseed64_step

#include_next <rdseedintrin.h>

#undef _rdseed16_step
#undef _rdseed32_step
#undef _rdseed64_step

#pragma GCC system_header

# 23 "rdseedintrin.h"
static inline int _rdseed16_step(unsigned short *p) {
  return getrandom(p, sizeof *p, 0) == sizeof *p;
}

static inline int _rdseed32_step(unsigned int *p) {
  return getrandom(p, sizeof *p, 0) == sizeof *p;
}

static inline int _rdseed64_step(unsigned long long *p) {
  return getrandom(p, sizeof *p, 0) == sizeof *p;
}

#endif
