// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=gnu17
#include <alloca.h>
#include <complex.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define max(a, b)                                                              \
  ({                                                                           \
    __typeof__(a) _a = (a);                                                    \
    __auto_type _b = (b);                                                      \
    _a > _b ? _a : _b;                                                         \
  })
#define ARRAY_SIZE(a)                                                          \
  (sizeof(a) / sizeof *(a) +                                                   \
   0 * sizeof(char[1 - 2 * __builtin_types_compatible_p(                       \
                               __typeof__(a), __typeof__(&(a)[0]))]))
#define kind(x)                                                                \
  _Generic((x),                                                                \
      int: "int",                                                              \
      double: "double",                                                        \
      char *: "char *",                                                        \
      const char *: "const char *",                                            \
      default: "other")
struct flex {
  int n;
  int data[];
};
struct zero {
  int n;
  int data[0];
};
union num {
  int i;
  float f;
};
static int counter;
__attribute__((constructor)) static void before(void) { counter = 100; }
static int classify(int c) {
  switch (c) {
  case 'a' ... 'z':
    return 1;
  case 'A' ... 'Z':
    return 2;
  case '0' ... '9':
    return 3;
  default:
    return 0;
  }
}
static int kr(a, b)
int a;
char b;
{
  return a + b;
}
static double sum(int n, int m, double a[n][m]) {
  double s = 0;
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < m; ++j)
      s += a[i][j];
  return s;
}
static int next(void) { return ++counter; }
int main(void) {
  printf("%d %d\n", counter, max(3, next()));
  int table[] = {[0 ... 3] = 7, [5] = 1};
  printf("%zu %d %d\n", ARRAY_SIZE(table), table[2], table[4]);
  printf("%s %s %s %s\n", kind(1), kind(2.0), kind("x"), kind(1L));
  printf("%d%d%d%d\n", classify('q'), classify('Q'), classify('5'),
         classify('-'));
  printf("%d\n", kr(1, 'A'));
  int n = 2, m = 3;
  double vla[n][m];
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < m; ++j)
      vla[i][j] = i * m + j;
  printf("%g %zu %zu\n", sum(n, m, vla), sizeof vla, sizeof vla[0]);
  double (*pv)[m] = vla;
  printf("%g\n", pv[1][2]);
  char *s = alloca(8);
  strcpy(s, "alloca");
  puts(s);
  int k = next() ?: 5, l = 0 ?: 6;
  printf("%d %d\n", k, l);
  union num u = (union num)1.0f;
  printf("%#x\n", u.i);
  struct flex *fl = malloc(sizeof *fl + 3 * sizeof(int));
  fl->n = 3;
  for (int i = 0; i < 3; ++i)
    fl->data[i] = i;
  printf("%d %zu\n", fl->data[2], sizeof(struct zero));
  free(fl);
  __int128 big = (__int128)1 << 100;
  printf("%llx %d\n", (unsigned long long)(big >> 64), __builtin_clzll(1));
  {
    __label__ out;
    for (int i = 0;; ++i)
      if (i == 3)
        goto out;
  out:
    puts("out");
  }
  int x = 5;
  x = (x++, x) + ({
        int y = x;
        y * 2;
      });
  printf("%d\n", x);
  printf("%s\n", __func__);
  printf("%d %d\n", __builtin_popcount(255), __builtin_expect(x > 1, 1));
  int over;
  printf("%d", __builtin_add_overflow(2147483647, 1, &over));
  printf(" %d\n", over);
  return 0;
}
