// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that return a structure, without a namespace.
#ifndef CPP2RUST_LIBRARY_MALLOC_H
#define CPP2RUST_LIBRARY_MALLOC_H

#define mallinfo(none) __system_mallinfo(none)
#define mallinfo2(none) __system_mallinfo2(none)
#include_next <malloc.h>
#undef mallinfo
#undef mallinfo2

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// Sets the ten fields.
void __cpp2rust_mallinfo(unsigned long *fields);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 26 "malloc.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline struct mallinfo2 mallinfo2(void) {
  unsigned long fields[10];
  __cpp2rust_mallinfo(fields);
  struct mallinfo2 info;
  info.arena = fields[0];
  info.ordblks = fields[1];
  info.smblks = fields[2];
  info.hblks = fields[3];
  info.hblkhd = fields[4];
  info.usmblks = fields[5];
  info.fsmblks = fields[6];
  info.uordblks = fields[7];
  info.fordblks = fields[8];
  info.keepcost = fields[9];
  return info;
}

static inline struct mallinfo mallinfo(void) {
  unsigned long fields[10];
  __cpp2rust_mallinfo(fields);
  struct mallinfo info;
  info.arena = (int)fields[0];
  info.ordblks = (int)fields[1];
  info.smblks = (int)fields[2];
  info.hblks = (int)fields[3];
  info.hblkhd = (int)fields[4];
  info.usmblks = (int)fields[5];
  info.fsmblks = (int)fields[6];
  info.uordblks = (int)fields[7];
  info.fordblks = (int)fields[8];
  info.keepcost = (int)fields[9];
  return info;
}
#ifdef __cplusplus
}
#endif
#endif
