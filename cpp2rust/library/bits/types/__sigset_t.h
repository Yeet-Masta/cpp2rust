// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The definition of glibc, which is translated, without a namespace.
#ifndef ____sigset_t_defined
#define ____sigset_t_defined

#define _SIGSET_NWORDS (1024 / (8 * sizeof(unsigned long int)))

// Not a system header, even if one includes it.
# 12 "bits/types/__sigset_t.h"
typedef struct {
  unsigned long __val[1024 / (8 * sizeof(unsigned long))];
} __sigset_t;

#endif
