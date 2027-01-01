// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C idioms: functions without prototypes, flexible array members with
// initialisers, va_list in a struct, offsetof through a null pointer, and
// pointers to integers of the other sign.
#include <signal.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct Flex {
  int n;
  char tag;
  short items[];
};
struct Flex flex = {3, 't', {10, 20, 30}};
static struct {
  char c;
  char text[];
} name = {'x', "hello"};
struct Args {
  int n;
  va_list ap;
};
struct Off {
  int a;
  char b[6];
  double c;
};
struct __attribute__((packed)) Pk {
  char c;
  float f;
};
static int apply(int (*f)(), int x) { return f(x); }
static int twice(int x) { return 2 * x; }
static int seven() { return 7; }
static void handler() { puts("signal"); }
static float half(x)
float x;
{
  return x / 2;
}
static int length(unsigned char *s) {
  int n = 0;
  while (*s++)
    n++;
  return n;
}
static void bump(unsigned *p) { ++*p; }
static int next(struct Args *args) { return va_arg(args->ap, int); }
static int total(int n, ...) {
  struct Args args;
  args.n = n;
  va_start(args.ap, n);
  int sum = 0;
  while (args.n--)
    sum = sum * 10 + next(&args);
  va_end(args.ap);
  return sum;
}
static __int128 wide(int n, ...) {
  va_list ap;
  va_start(ap, n);
  __int128 r = va_arg(ap, __int128) + va_arg(ap, int);
  va_end(ap);
  return r;
}
int main(void) {
  printf("%d %c %d %d %d\n", flex.n, flex.tag, flex.items[0], flex.items[1],
         flex.items[2]);
  flex.items[1] += 5;
  printf("%d %s\n", flex.items[1], name.text);
  printf("%d %d\n", apply(twice, 21), apply(seven, 1));
  signal(SIGUSR1, handler);
  raise(SIGUSR1);
  printf("%g\n", half(5.0));
  printf("%d\n", length("four"));
  int i = -1;
  bump(&i);
  printf("%d\n", i);
  printf("%d\n", total(3, 1, 2, 3));
  printf("%d\n", (int)(wide(2, ((__int128)1) << 100, 5) >> 99));
  printf("%zu %zu\n", (size_t)&((struct Off *)0)->b,
         (size_t)&((struct Off *)0)->c);
  struct Pk pk = {'a', 1.5f};
  printf("%d\n", pk.f == 1.5f && pk.f != 2);
  if (i == 77)
    printf("%d %d\n", i / 0, i << 40);
  i ? (void)puts("yes") : 0;
  i == 0 ? (i = 5) : 0;
  printf("%d\n", i);
  return 0;
}
