// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The bytes, or the code units, of a character that isn't complete. This is
// without a namespace.
#ifndef ____mbstate_t_defined
#define ____mbstate_t_defined 1

// Not a system header, even if one includes it.
# 11 "bits/types/__mbstate_t.h"
typedef struct {
  int __count;
  unsigned int __value;
} __mbstate_t;

#endif
