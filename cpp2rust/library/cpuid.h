// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef CPP2RUST_LIBRARY_CPUID_H
#define CPP2RUST_LIBRARY_CPUID_H

#define __get_cpuid_max __clang_get_cpuid_max
#define __get_cpuid __clang_get_cpuid
#define __get_cpuid_count __clang_get_cpuid_count
#define __cpuidex __clang_cpuidex

#include_next <cpuid.h>

#undef __get_cpuid_max
#undef __get_cpuid
#undef __get_cpuid_count
#undef __cpuidex
#undef __cpuid
#undef __cpuid_count

#pragma GCC system_header

#define __cpuid(leaf, eax, ebx, ecx, edx)                                      \
  __asm__("cpuid" : "=a"(eax), "=b"(ebx), "=c"(ecx), "=d"(edx) : "0"(leaf))
#define __cpuid_count(leaf, count, eax, ebx, ecx, edx)                         \
  __asm__("cpuid"                                                              \
          : "=a"(eax), "=b"(ebx), "=c"(ecx), "=d"(edx)                         \
          : "0"(leaf), "2"(count))

# 31 "cpuid.h"
static inline unsigned int __get_cpuid_max(unsigned int leaf,
                                           unsigned int *sig) {
  unsigned int eax, ebx, ecx, edx;
  __cpuid(leaf, eax, ebx, ecx, edx);
  if (sig)
    *sig = ebx;
  return eax;
}

static inline int __get_cpuid(unsigned int leaf, unsigned int *eax,
                              unsigned int *ebx, unsigned int *ecx,
                              unsigned int *edx) {
  unsigned int max = __get_cpuid_max(leaf & 0x80000000, 0);
  if (max == 0 || max < leaf)
    return 0;
  __cpuid(leaf, *eax, *ebx, *ecx, *edx);
  return 1;
}

static inline int __get_cpuid_count(unsigned int leaf, unsigned int subleaf,
                                    unsigned int *eax, unsigned int *ebx,
                                    unsigned int *ecx, unsigned int *edx) {
  unsigned int max = __get_cpuid_max(leaf & 0x80000000, 0);
  if (max == 0 || max < leaf)
    return 0;
  __cpuid_count(leaf, subleaf, *eax, *ebx, *ecx, *edx);
  return 1;
}

static inline void __cpuidex(int info[4], int leaf, int subleaf) {
  __cpuid_count(leaf, subleaf, info[0], info[1], info[2], info[3]);
}

#endif
