// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c23
#include <stdbit.h>
#include <stdio.h>
#define ALL(x)                                                                 \
  printf("%u %u %u %u %u %u %u %u %u %u %d %u %llu %llu\n",                    \
         stdc_leading_zeros(x), stdc_leading_ones(x), stdc_trailing_zeros(x),  \
         stdc_trailing_ones(x), stdc_first_leading_zero(x),                    \
         stdc_first_leading_one(x), stdc_first_trailing_zero(x),               \
         stdc_first_trailing_one(x), stdc_count_zeros(x), stdc_count_ones(x),  \
         stdc_has_single_bit(x), stdc_bit_width(x),                            \
         (unsigned long long)stdc_bit_floor(x),                                \
         (unsigned long long)stdc_bit_ceil(x))
int main() {
  ALL((unsigned char)0);
  ALL((unsigned char)255);
  ALL((unsigned char)20);
  ALL((unsigned short)1);
  ALL(0u);
  ALL(100u);
  ALL(~0u >> 1);
  ALL(64ul);
  ALL(~0ull / 3);
  printf("%u %u\n", stdc_leading_zeros_uc(3), stdc_bit_ceil_ull(33));
  printf("%d %d %d %d\n", __builtin_clzg(1u), __builtin_ctzg(8ull),
         __builtin_popcountg((unsigned char)7), __builtin_clzg(0u, -1));
}
