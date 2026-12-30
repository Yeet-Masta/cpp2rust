// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <limits.h>
#include <stdint.h>
#include <stdio.h>
int main(void) {
  int r;
  unsigned u;
  long l;
  unsigned long ul;
  unsigned char c;
  short s;
  long long ll;
  printf("%d ", __builtin_add_overflow(INT_MAX, 1, &r));
  printf("%d ", r);
  printf("%d ", __builtin_sub_overflow(1u, 2u, &u));
  printf("%u ", u);
  printf("%d ", __builtin_sub_overflow(1u, 2u, &r));
  printf("%d ", r);
  r = 5;
  if (!__builtin_mul_overflow(r, r, &r))
    printf("%d ", r);
  int *p = &r;
  if (__builtin_mul_overflow(*p, INT_MAX, p))
    printf("[%d] ", *p);
  size_t n = SIZE_MAX, z;
  printf("%d %zu ", __builtin_add_overflow(n, 1, &z), z);
  printf("%d ", __builtin_add_overflow(200, 55, &c));
  printf("%d ", c);
  printf("%d ", __builtin_sadd_overflow(INT_MIN, -1, &r));
  printf("%d ", r);
  printf("%d ", __builtin_umull_overflow(ULONG_MAX, 2, &ul));
  printf("%lu ", ul);
  printf("%d ", __builtin_ssubll_overflow(LLONG_MIN, 1, &ll));
  printf("%lld ", ll);
  int64_t a = -3;
  uint8_t b = 7;
  printf("%d %d\n", __builtin_mul_overflow(a, b, &s), s);
  int arr[2] = {1, 2};
  __builtin_add_overflow(arr[0], arr[1], &arr[0]);
  printf("%d %d\n", arr[0], __builtin_smull_overflow(4, 5, &l) ? -1 : (int)l);
  return 0;
}
