// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Old and GNU C: names that are Rust keywords or those of library functions,
// labels in statement expressions, complex integers, strings longer than their
// array, unused operands of asm, and constant conditions with side effects.
#pragma clang diagnostic ignored "-Wexcess-initializers"
#include <stdio.h>
#include <string.h>

#define hypot(a, b) ((a) * 10 + (b))
typedef struct {
  int fn, impl, match;
} trait;

static char cut[3] = "abcdef";

static int calls;
static int count(void) { return ++calls; }

static int find(const int *values, int n, int wanted) {
  return ({
    int i = 0, found = -1;
  again:
    if (i < n) {
      if (values[i] == wanted) {
        found = i;
        goto done;
      }
      i++;
      goto again;
    }
  done:
    found;
  });
}

static __complex__ int multiply(__complex__ int a, __complex__ int b) {
  return a * b;
}

static int old(a, b)
int a;
char b;
{
  return a + b;
}

int main(void) {
  trait self = {1, 2, 3};
  int type = self.fn + self.impl, mod = self.match;
  printf("%d %d %d\n", type, mod, hypot(type, mod));
  printf("%.3s\n", cut);
  int values[] = {4, 8, 15, 16};
  printf("%d %d\n", find(values, 4, 15), find(values, 4, 5));
  __complex__ int z = multiply(1 + 2i, 3 - 1i);
  printf("%d %d\n", __real__ z, __imag__ z);
  if (count() || 1)
    count();
  if ((count(), 0))
    puts("never");
  printf("%d\n", calls);
  int unused = 3;
  __asm__ volatile("" : "+r"(unused));
  __asm__("" : : "r"(unused), "m"(values));
  printf("%d %d\n", unused, old(1, 'a'));
  return 0;
}
