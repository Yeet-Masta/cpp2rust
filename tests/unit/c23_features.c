// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c23
#include <stdbit.h>
#include <stdckdint.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
constexpr int size = 4;
enum color : unsigned char { red, green = 200 };
struct point {
  int x, y;
};
static_assert(sizeof(enum color) == 1);
[[nodiscard]] static int unnamed(int, int b) { return b; }
[[noreturn]] static void quit(void) { exit(0); }
static int variadic(...) { return 3; }
#include <stdarg.h>
static int total(int n, ...) {
  va_list ap;
  va_start(ap);
  int s = 0;
  while (n--)
    s += va_arg(ap, int);
  va_end(ap);
  return s;
}
int main() {
  auto i = 1'000'000;
  typeof(i) j = 0b1010;
  typeof_unqual(const int) k = 3;
  k += j;
  int arr[size] = {};
  bool t = true;
  int *p = nullptr;
  nullptr_t np = nullptr;
  printf("%d %d %d %d %d %d %d\n", i, j, k, arr[3], t, p == nullptr,
         np == nullptr);
  _BitInt(37) wide = 1;
  wide <<= 35;
  unsigned _BitInt(5) small = 31;
  small++;
  printf("%lld %d\n", (long long)wide, (int)small);
  int r;
  printf("%d", ckd_mul(&r, 65536, 65536));
  printf(" %d\n", r);
  printf("%u %u %u %d\n", stdc_leading_zeros(1u), stdc_count_ones(7u),
         stdc_bit_ceil(9u), stdc_has_single_bit(8u));
  struct point pt = {.y = 2};
  printf("%d %d %d\n", pt.x, green, unnamed(1, 2));
  printf("%d %d\n", variadic(1, "a"), total(3, 1, 2, 3));
  const unsigned char *u = u8"é";
  printf("%d\n", u[0]);
  char *d = strdup("dup"), *e = strndup("dupe", 2);
  printf("%s %s\n", d, e);
  free(d);
  free(e);
  switch (i) {
  case 1:
    [[fallthrough]];
  default:
  label:
  }
  int *q = &(int){5};
  ++*q;
  printf("%d\n", *q);
#if __has_c_attribute(nodiscard) && defined(__STDC_VERSION__) &&               \
    __STDC_VERSION__ >= 202311L
  puts("c23");
#elifdef FOO
#endif
  printf("%b %#B\n", 5u, 5u);
  quit();
}
