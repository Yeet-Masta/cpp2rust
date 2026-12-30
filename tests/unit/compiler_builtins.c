// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <string.h>
int f(int x) {
  switch (x) {
  case 1:
    return 2;
  default:
    __builtin_unreachable();
  }
}
int main(void) {
  printf("%d %d %d ", __builtin_ctz(8), __builtin_ctzl(16),
         __builtin_ctzll(32));
  printf("%d %d %d ", __builtin_clz(8), __builtin_clzl(16),
         __builtin_clzll(32));
  printf("%d %d %d ", __builtin_popcount(7), __builtin_popcountl(255),
         __builtin_popcountll(~0ull));
  printf("%d %d %d ", __builtin_parity(7), __builtin_parityl(3),
         __builtin_parityll(1));
  printf("%d %d %d ", __builtin_ffs(0), __builtin_ffsl(4), __builtin_ffsll(8));
  printf("%x %x %llx ", __builtin_bswap16(0x1234),
         __builtin_bswap32(0x12345678),
         (unsigned long long)__builtin_bswap64(1));
  printf("%d ", __builtin_clrsb(-1));
  printf("%zu %d %d ", __builtin_strlen("abc"), __builtin_strcmp("a", "b") < 0,
         __builtin_memcmp("a", "a", 1));
  char b[8];
  __builtin_memset(b, 'x', 7);
  b[7] = 0;
  printf("%s ", b);
  __builtin_memmove(b + 1, b, 3);
  __builtin_strcpy(b, "hey");
  printf("%s ", b);
  printf("%d ", f(1));
  printf("%d %d %d ", __builtin_isnan(0.0), __builtin_isinf(1.0),
         __builtin_abs(-4));
  printf("%g %g %g ", __builtin_fabs(-1.5), __builtin_huge_val(),
         __builtin_sqrt(4.0));
  printf("%d ", __builtin_constant_p(3));
  printf("%d ", __builtin_types_compatible_p(int, int));
  printf("%d ", __builtin_choose_expr(1, 5, "x"));
  int e = __builtin_expect(1, 1);
  if (__builtin_expect(!!(e == 1), 1))
    printf("y ");
  __builtin_prefetch(b);
  printf("%d ", __builtin_signbit(-1.0) != 0);
  printf("%g ", __builtin_copysign(2.0, -1.0));
  int *q = __builtin_alloca(8);
  q[1] = 3;
  printf("%d ", q[1]);
  printf("%d %d ", __builtin_rotateleft32(1u, 4), __builtin_rotateright8(1, 1));
  printf("%x\n", __builtin_bitreverse8(1));
  __builtin_printf("%d\n", 3);
  int *z = __builtin_assume_aligned(q, 4);
  printf("%d\n", z[1]);
  __builtin_assume(e == 1);
  printf("%d\n", __builtin_isfinite(1.0) + __builtin_isgreater(2.0, 1.0));
  if (!e)
    __builtin_trap();
}
