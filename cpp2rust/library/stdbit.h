// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions for one type are the generic ones, which the converter
// translates.
#ifndef CPP2RUST_LIBRARY_STDBIT_H
#define CPP2RUST_LIBRARY_STDBIT_H

#include_next <stdbit.h>

#pragma GCC system_header

#undef stdc_leading_zeros_uc
#define stdc_leading_zeros_uc(x)                                               \
  __builtin_stdc_leading_zeros((unsigned char)(x))
#undef stdc_leading_zeros_us
#define stdc_leading_zeros_us(x)                                               \
  __builtin_stdc_leading_zeros((unsigned short)(x))
#undef stdc_leading_zeros_ui
#define stdc_leading_zeros_ui(x) __builtin_stdc_leading_zeros((unsigned int)(x))
#undef stdc_leading_zeros_ul
#define stdc_leading_zeros_ul(x)                                               \
  __builtin_stdc_leading_zeros((unsigned long)(x))
#undef stdc_leading_zeros_ull
#define stdc_leading_zeros_ull(x)                                              \
  __builtin_stdc_leading_zeros((unsigned long long)(x))
#undef stdc_leading_ones_uc
#define stdc_leading_ones_uc(x) __builtin_stdc_leading_ones((unsigned char)(x))
#undef stdc_leading_ones_us
#define stdc_leading_ones_us(x) __builtin_stdc_leading_ones((unsigned short)(x))
#undef stdc_leading_ones_ui
#define stdc_leading_ones_ui(x) __builtin_stdc_leading_ones((unsigned int)(x))
#undef stdc_leading_ones_ul
#define stdc_leading_ones_ul(x) __builtin_stdc_leading_ones((unsigned long)(x))
#undef stdc_leading_ones_ull
#define stdc_leading_ones_ull(x)                                               \
  __builtin_stdc_leading_ones((unsigned long long)(x))
#undef stdc_trailing_zeros_uc
#define stdc_trailing_zeros_uc(x)                                              \
  __builtin_stdc_trailing_zeros((unsigned char)(x))
#undef stdc_trailing_zeros_us
#define stdc_trailing_zeros_us(x)                                              \
  __builtin_stdc_trailing_zeros((unsigned short)(x))
#undef stdc_trailing_zeros_ui
#define stdc_trailing_zeros_ui(x)                                              \
  __builtin_stdc_trailing_zeros((unsigned int)(x))
#undef stdc_trailing_zeros_ul
#define stdc_trailing_zeros_ul(x)                                              \
  __builtin_stdc_trailing_zeros((unsigned long)(x))
#undef stdc_trailing_zeros_ull
#define stdc_trailing_zeros_ull(x)                                             \
  __builtin_stdc_trailing_zeros((unsigned long long)(x))
#undef stdc_trailing_ones_uc
#define stdc_trailing_ones_uc(x)                                               \
  __builtin_stdc_trailing_ones((unsigned char)(x))
#undef stdc_trailing_ones_us
#define stdc_trailing_ones_us(x)                                               \
  __builtin_stdc_trailing_ones((unsigned short)(x))
#undef stdc_trailing_ones_ui
#define stdc_trailing_ones_ui(x) __builtin_stdc_trailing_ones((unsigned int)(x))
#undef stdc_trailing_ones_ul
#define stdc_trailing_ones_ul(x)                                               \
  __builtin_stdc_trailing_ones((unsigned long)(x))
#undef stdc_trailing_ones_ull
#define stdc_trailing_ones_ull(x)                                              \
  __builtin_stdc_trailing_ones((unsigned long long)(x))
#undef stdc_first_leading_zero_uc
#define stdc_first_leading_zero_uc(x)                                          \
  __builtin_stdc_first_leading_zero((unsigned char)(x))
#undef stdc_first_leading_zero_us
#define stdc_first_leading_zero_us(x)                                          \
  __builtin_stdc_first_leading_zero((unsigned short)(x))
#undef stdc_first_leading_zero_ui
#define stdc_first_leading_zero_ui(x)                                          \
  __builtin_stdc_first_leading_zero((unsigned int)(x))
#undef stdc_first_leading_zero_ul
#define stdc_first_leading_zero_ul(x)                                          \
  __builtin_stdc_first_leading_zero((unsigned long)(x))
#undef stdc_first_leading_zero_ull
#define stdc_first_leading_zero_ull(x)                                         \
  __builtin_stdc_first_leading_zero((unsigned long long)(x))
#undef stdc_first_leading_one_uc
#define stdc_first_leading_one_uc(x)                                           \
  __builtin_stdc_first_leading_one((unsigned char)(x))
#undef stdc_first_leading_one_us
#define stdc_first_leading_one_us(x)                                           \
  __builtin_stdc_first_leading_one((unsigned short)(x))
#undef stdc_first_leading_one_ui
#define stdc_first_leading_one_ui(x)                                           \
  __builtin_stdc_first_leading_one((unsigned int)(x))
#undef stdc_first_leading_one_ul
#define stdc_first_leading_one_ul(x)                                           \
  __builtin_stdc_first_leading_one((unsigned long)(x))
#undef stdc_first_leading_one_ull
#define stdc_first_leading_one_ull(x)                                          \
  __builtin_stdc_first_leading_one((unsigned long long)(x))
#undef stdc_first_trailing_zero_uc
#define stdc_first_trailing_zero_uc(x)                                         \
  __builtin_stdc_first_trailing_zero((unsigned char)(x))
#undef stdc_first_trailing_zero_us
#define stdc_first_trailing_zero_us(x)                                         \
  __builtin_stdc_first_trailing_zero((unsigned short)(x))
#undef stdc_first_trailing_zero_ui
#define stdc_first_trailing_zero_ui(x)                                         \
  __builtin_stdc_first_trailing_zero((unsigned int)(x))
#undef stdc_first_trailing_zero_ul
#define stdc_first_trailing_zero_ul(x)                                         \
  __builtin_stdc_first_trailing_zero((unsigned long)(x))
#undef stdc_first_trailing_zero_ull
#define stdc_first_trailing_zero_ull(x)                                        \
  __builtin_stdc_first_trailing_zero((unsigned long long)(x))
#undef stdc_first_trailing_one_uc
#define stdc_first_trailing_one_uc(x)                                          \
  __builtin_stdc_first_trailing_one((unsigned char)(x))
#undef stdc_first_trailing_one_us
#define stdc_first_trailing_one_us(x)                                          \
  __builtin_stdc_first_trailing_one((unsigned short)(x))
#undef stdc_first_trailing_one_ui
#define stdc_first_trailing_one_ui(x)                                          \
  __builtin_stdc_first_trailing_one((unsigned int)(x))
#undef stdc_first_trailing_one_ul
#define stdc_first_trailing_one_ul(x)                                          \
  __builtin_stdc_first_trailing_one((unsigned long)(x))
#undef stdc_first_trailing_one_ull
#define stdc_first_trailing_one_ull(x)                                         \
  __builtin_stdc_first_trailing_one((unsigned long long)(x))
#undef stdc_count_zeros_uc
#define stdc_count_zeros_uc(x) __builtin_stdc_count_zeros((unsigned char)(x))
#undef stdc_count_zeros_us
#define stdc_count_zeros_us(x) __builtin_stdc_count_zeros((unsigned short)(x))
#undef stdc_count_zeros_ui
#define stdc_count_zeros_ui(x) __builtin_stdc_count_zeros((unsigned int)(x))
#undef stdc_count_zeros_ul
#define stdc_count_zeros_ul(x) __builtin_stdc_count_zeros((unsigned long)(x))
#undef stdc_count_zeros_ull
#define stdc_count_zeros_ull(x)                                                \
  __builtin_stdc_count_zeros((unsigned long long)(x))
#undef stdc_count_ones_uc
#define stdc_count_ones_uc(x) __builtin_stdc_count_ones((unsigned char)(x))
#undef stdc_count_ones_us
#define stdc_count_ones_us(x) __builtin_stdc_count_ones((unsigned short)(x))
#undef stdc_count_ones_ui
#define stdc_count_ones_ui(x) __builtin_stdc_count_ones((unsigned int)(x))
#undef stdc_count_ones_ul
#define stdc_count_ones_ul(x) __builtin_stdc_count_ones((unsigned long)(x))
#undef stdc_count_ones_ull
#define stdc_count_ones_ull(x)                                                 \
  __builtin_stdc_count_ones((unsigned long long)(x))
#undef stdc_has_single_bit_uc
#define stdc_has_single_bit_uc(x)                                              \
  __builtin_stdc_has_single_bit((unsigned char)(x))
#undef stdc_has_single_bit_us
#define stdc_has_single_bit_us(x)                                              \
  __builtin_stdc_has_single_bit((unsigned short)(x))
#undef stdc_has_single_bit_ui
#define stdc_has_single_bit_ui(x)                                              \
  __builtin_stdc_has_single_bit((unsigned int)(x))
#undef stdc_has_single_bit_ul
#define stdc_has_single_bit_ul(x)                                              \
  __builtin_stdc_has_single_bit((unsigned long)(x))
#undef stdc_has_single_bit_ull
#define stdc_has_single_bit_ull(x)                                             \
  __builtin_stdc_has_single_bit((unsigned long long)(x))
#undef stdc_bit_width_uc
#define stdc_bit_width_uc(x) __builtin_stdc_bit_width((unsigned char)(x))
#undef stdc_bit_width_us
#define stdc_bit_width_us(x) __builtin_stdc_bit_width((unsigned short)(x))
#undef stdc_bit_width_ui
#define stdc_bit_width_ui(x) __builtin_stdc_bit_width((unsigned int)(x))
#undef stdc_bit_width_ul
#define stdc_bit_width_ul(x) __builtin_stdc_bit_width((unsigned long)(x))
#undef stdc_bit_width_ull
#define stdc_bit_width_ull(x) __builtin_stdc_bit_width((unsigned long long)(x))
#undef stdc_bit_floor_uc
#define stdc_bit_floor_uc(x) __builtin_stdc_bit_floor((unsigned char)(x))
#undef stdc_bit_floor_us
#define stdc_bit_floor_us(x) __builtin_stdc_bit_floor((unsigned short)(x))
#undef stdc_bit_floor_ui
#define stdc_bit_floor_ui(x) __builtin_stdc_bit_floor((unsigned int)(x))
#undef stdc_bit_floor_ul
#define stdc_bit_floor_ul(x) __builtin_stdc_bit_floor((unsigned long)(x))
#undef stdc_bit_floor_ull
#define stdc_bit_floor_ull(x) __builtin_stdc_bit_floor((unsigned long long)(x))
#undef stdc_bit_ceil_uc
#define stdc_bit_ceil_uc(x) __builtin_stdc_bit_ceil((unsigned char)(x))
#undef stdc_bit_ceil_us
#define stdc_bit_ceil_us(x) __builtin_stdc_bit_ceil((unsigned short)(x))
#undef stdc_bit_ceil_ui
#define stdc_bit_ceil_ui(x) __builtin_stdc_bit_ceil((unsigned int)(x))
#undef stdc_bit_ceil_ul
#define stdc_bit_ceil_ul(x) __builtin_stdc_bit_ceil((unsigned long)(x))
#undef stdc_bit_ceil_ull
#define stdc_bit_ceil_ull(x) __builtin_stdc_bit_ceil((unsigned long long)(x))

#endif
