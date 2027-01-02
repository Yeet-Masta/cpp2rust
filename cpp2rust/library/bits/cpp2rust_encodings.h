// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// What <text_encoding> uses.
#ifndef CPP2RUST_ENCODINGS_H
#define CPP2RUST_ENCODINGS_H

#include <langinfo.h>
#include <locale.h>
#include <string_view>

// Not a system header, even if one includes it.
# 15 "bits/cpp2rust_encodings.h"
namespace std {
// The next letter or digit, in lower case, or 0. A zero that doesn't directly
// follow a digit doesn't count.
constexpr char __cpp2rust_next_of_encoding(string_view name, size_t &pos,
                                           bool &after_digit) {
  while (pos < name.size()) {
    char c = name[pos++];
    if (c >= 'A' && c <= 'Z') {
      c = char(c - 'A' + 'a');
    }
    bool digit = c >= '0' && c <= '9';
    if (!digit && !(c >= 'a' && c <= 'z')) {
      after_digit = false;
      continue;
    }
    if (c == '0' && !after_digit) {
      continue;
    }
    after_digit = digit;
    return c;
  }
  return 0;
}

// Whether two names are of the same encoding: 3.2 of UTS 22.
constexpr bool __cpp2rust_same_encoding(string_view a, string_view b) {
  size_t i = 0, j = 0;
  bool digit_a = false, digit_b = false;
  while (true) {
    char c = std::__cpp2rust_next_of_encoding(a, i, digit_a);
    if (c != std::__cpp2rust_next_of_encoding(b, j, digit_b)) {
      return false;
    }
    if (c == 0) {
      return true;
    }
  }
}

// The name of the encoding of the locale of the environment.
inline string_view __cpp2rust_environment_encoding() {
  string_view name;
  if (locale_t locale = ::newlocale(LC_CTYPE_MASK, "", (locale_t)0)) {
    name = ::nl_langinfo_l(CODESET, locale);
    ::freelocale(locale);
  }
  return name;
}
} // namespace std
#endif
