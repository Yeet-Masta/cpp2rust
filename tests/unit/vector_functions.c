// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
typedef int v4 __attribute__((vector_size(16)));
typedef unsigned u4 __attribute__((vector_size(16)));
typedef float f4 __attribute__((vector_size(16)));
typedef signed char b8 __attribute__((vector_size(8)));
#define show(v)                                                                \
  printf("%g %g %g %g\n", (double)(v)[0], (double)(v)[1], (double)(v)[2],      \
         (double)(v)[3])
int main(void) {
  v4 a = {4, -7, 2, 9}, b = {1, 2, 3, -4};
  f4 f = {1.5f, -2.25f, 9, 0.5f}, g = {2, 2, 2, 2};
  u4 u = {1, 2, 0x80000000u, 4};
  show(__builtin_elementwise_max(a, b));
  show(__builtin_elementwise_min(a, b));
  show(__builtin_elementwise_abs(a));
  show(__builtin_elementwise_abs(f));
  show(__builtin_elementwise_ceil(f));
  show(__builtin_elementwise_floor(f));
  show(__builtin_elementwise_sqrt(__builtin_elementwise_abs(f)));
  show(__builtin_elementwise_trunc(f));
  show(__builtin_elementwise_round(f));
  show(__builtin_elementwise_rint(f));
  show(__builtin_elementwise_roundeven(f));
  show(__builtin_elementwise_sin(f));
  show(__builtin_elementwise_cos(f));
  show(__builtin_elementwise_exp(f));
  show(__builtin_elementwise_log(g));
  show(__builtin_elementwise_pow(g, f));
  show(__builtin_elementwise_copysign(g, f));
  show(__builtin_elementwise_fma(f, g, f));
  show(__builtin_elementwise_max(f, g));
  show(__builtin_elementwise_add_sat(a, (v4){2147483647, 1, 1, 1}));
  show(__builtin_elementwise_sub_sat(u, (u4){2, 1, 1, 5}));
  show(__builtin_elementwise_popcount(u));
  show(__builtin_elementwise_bitreverse(u));
  printf("%d %d %d %d\n", __builtin_reduce_add(a), __builtin_reduce_mul(a),
         __builtin_reduce_max(a), __builtin_reduce_min(a));
  printf("%d %d %d\n", __builtin_reduce_and(a), __builtin_reduce_or(a),
         __builtin_reduce_xor(a));
  printf("%g %g\n", __builtin_reduce_max(f), __builtin_reduce_min(f));
  printf("%g\n", __builtin_reduce_in_order_fadd(f, 1.0f));
  printf("%d %d %g\n", __builtin_elementwise_max(3, 5),
         __builtin_elementwise_abs(-3), __builtin_elementwise_sqrt(2.0));
  b8 c = {1, 2, 3, 4, 5, 6, 7, 100};
  printf("%d\n", __builtin_reduce_add(c));
}
