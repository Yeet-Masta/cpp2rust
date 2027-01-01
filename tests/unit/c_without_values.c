// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C functions that return no value, and an enum declared before its
// enumerators.
#pragma clang diagnostic ignored "-Wreturn-mismatch"
#include <stdio.h>
typedef enum foo E;
enum foo { e0, e1 };
struct {
  E eval;
} s;
static E next(E e) { return e == e0 ? e1 : e0; }
static int early(int x) {
  if (x)
    return;
  return 3;
}
int main(void) {
  s.eval = next(e0);
  switch (s.eval) {
  case e0:
    puts("0");
    break;
  case e1:
    puts("1");
  }
  early(1);
  printf("%d\n", early(0));
  return 0;
}
