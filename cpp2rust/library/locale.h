// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// localeconv, whose result has pointers. Without a namespace.
#ifndef CPP2RUST_LIBRARY_LOCALE_H
#define CPP2RUST_LIBRARY_LOCALE_H

#define localeconv(...) __system_localeconv(__VA_ARGS__)
#include_next <locale.h>
#undef localeconv

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// The members of struct lconv in order, but the strings apart.
char *__cpp2rust_locale_string(int index);
char __cpp2rust_locale_number(int index);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 25 "locale.h"
static inline struct lconv *localeconv(void) {
  static struct lconv result;
  char **strings[] = {&result.decimal_point,     &result.thousands_sep,
                      &result.grouping,          &result.int_curr_symbol,
                      &result.currency_symbol,   &result.mon_decimal_point,
                      &result.mon_thousands_sep, &result.mon_grouping,
                      &result.positive_sign,     &result.negative_sign};
  for (int i = 0; i < 10; ++i) {
    *strings[i] = __cpp2rust_locale_string(i);
  }
  result.int_frac_digits = __cpp2rust_locale_number(0);
  result.frac_digits = __cpp2rust_locale_number(1);
  result.p_cs_precedes = __cpp2rust_locale_number(2);
  result.p_sep_by_space = __cpp2rust_locale_number(3);
  result.n_cs_precedes = __cpp2rust_locale_number(4);
  result.n_sep_by_space = __cpp2rust_locale_number(5);
  result.p_sign_posn = __cpp2rust_locale_number(6);
  result.n_sign_posn = __cpp2rust_locale_number(7);
  result.int_p_cs_precedes = __cpp2rust_locale_number(8);
  result.int_p_sep_by_space = __cpp2rust_locale_number(9);
  result.int_n_cs_precedes = __cpp2rust_locale_number(10);
  result.int_n_sep_by_space = __cpp2rust_locale_number(11);
  result.int_p_sign_posn = __cpp2rust_locale_number(12);
  result.int_n_sign_posn = __cpp2rust_locale_number(13);
  return &result;
}

#endif
