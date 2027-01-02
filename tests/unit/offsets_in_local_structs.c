// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Structs that offsetof defines.

#include <stddef.h>
#include <stdio.h>

int main(void) {
  printf("%d\n", (int)__builtin_offsetof(
                     struct {
                       int a;
                       int b;
                     },
                     b));
  printf("%d\n", (int)offsetof(
                     struct P {
                       char a;
                       struct {
                         short s;
                         int q;
                       } in;
                     },
                     in.q));
  return 0;
}
