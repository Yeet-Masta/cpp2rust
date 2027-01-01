// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions and variables with several names, and one chosen at startup.
#include <stdio.h>
static int impl(int x) { return x * 2; }
int pub(int x) __attribute__((alias("impl")));
extern __typeof(impl) pub2 __attribute__((weak, alias("impl")));
int counter = 3;
extern int counter_alias __attribute__((alias("counter")));
static int (*resolve(void))(int) { return impl; }
int chosen(int x) __attribute__((ifunc("resolve")));
int main(void) {
  counter_alias++;
  printf("%d %d %d %d\n", pub(2), pub2(3), counter, chosen(4));
  int (*f)(int) = pub;
  return f(1) - 2;
}
