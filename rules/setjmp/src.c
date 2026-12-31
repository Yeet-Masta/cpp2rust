// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <setjmp.h>

void f1(unsigned long a0, unsigned long a1, int a2) {
  return __cpp2rust_longjmp(a0, a1, a2);
}
