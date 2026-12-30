// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [basic.string]. std::string has translation rules. The strings of the other
// types of characters are partial specializations, one for each, that have to
// come before the class is used.
#ifndef __CPP2RUST_BASIC_STRING_H
#define __CPP2RUST_BASIC_STRING_H 1

#include <bits/c++config.h>
#include <bits/char_traits.h>
#include <bits/functexcept.h>
#include <bits/functional_hash.h>
#include <bits/stl_iterator.h>
#include <bits/stl_iterator_base_funcs.h>
#include <bits/stringfwd.h>
#include <bits/version.h>
#include <initializer_list>
#include <iosfwd>
#include <type_traits>
#if __cplusplus >= 201703L
#include <string_view>
#endif
#if __cplusplus >= 202002L
#include <bits/ranges_base.h>
#include <compare>
#endif

#define __CPP2RUST_CHAR wchar_t
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_CHAR
#define __CPP2RUST_CHAR char16_t
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_CHAR
#define __CPP2RUST_CHAR char32_t
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_CHAR
#ifdef _GLIBCXX_USE_CHAR8_T
#define __CPP2RUST_CHAR char8_t
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_CHAR
#endif
#if __cplusplus >= 202002L
#define __CPP2RUST_CHAR char
#define __CPP2RUST_REQUIRES requires(!is_same_v<T, char_traits<char>>)
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_REQUIRES
#undef __CPP2RUST_CHAR
#endif

#include_next <bits/basic_string.h>

// Not a system header, even if one includes it.
# 56 "bits/basic_string.h"
namespace std {
// Only a use instantiates the hash of std::string.
#define __CPP2RUST_STRING_HASH(C)                                              \
  template <> struct hash<basic_string<C>> {                                   \
    typedef size_t result_type;                                                \
    typedef basic_string<C> argument_type;                                     \
    template <class S = string>                                                \
    size_t operator()(const basic_string<C> &chars) const noexcept {           \
      return hash<S>()(S(reinterpret_cast<const char *>(chars.data()),         \
                         chars.size() * sizeof(C)));                           \
    }                                                                          \
  }
__CPP2RUST_STRING_HASH(wchar_t);
__CPP2RUST_STRING_HASH(char16_t);
__CPP2RUST_STRING_HASH(char32_t);
#ifdef _GLIBCXX_USE_CHAR8_T
__CPP2RUST_STRING_HASH(char8_t);
#endif
#undef __CPP2RUST_STRING_HASH
} // namespace std
#endif
