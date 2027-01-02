// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [basic.string]. std::string has translation rules. The other strings are
// partial specializations, that have to come before the class is used.
#ifndef __CPP2RUST_BASIC_STRING_H
#define __CPP2RUST_BASIC_STRING_H 1

#include <bits/c++config.h>
#include <bits/char_traits.h>
#include <bits/cpp2rust_allocator.h>
#include <bits/functexcept.h>
#include <bits/functional_hash.h>
#include <bits/localefwd.h>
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

// Not a system header, even if one includes it.
# 33 "bits/basic_string.h"
// Constraints before C++20; see AddLibraryKeywords.
#if __cplusplus >= 202002L
#define __CPP2RUST_REQUIRES requires
#else
#define __CPP2RUST_REQUIRES __cpp2rust_requires
#endif
#ifdef _GLIBCXX_USE_CHAR8_T
#define __CPP2RUST_IS_CHAR8(C) is_same<C, char8_t>::value
#else
#define __CPP2RUST_IS_CHAR8(C) false
#endif
// Whether C is a type of characters with a string above.
#define __CPP2RUST_HAS_STRING(C)                                               \
  (is_same<C, char>::value || is_same<C, wchar_t>::value ||                    \
   is_same<C, char16_t>::value || is_same<C, char32_t>::value ||               \
   __CPP2RUST_IS_CHAR8(C))

#define __CPP2RUST_STRING                                                      \
  template <class T, class A> class basic_string<__CPP2RUST_CHAR, T, A>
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
#undef __CPP2RUST_STRING

// Those of char that aren't std::string.
#define __CPP2RUST_STREAMS
#define __CPP2RUST_CHAR char
#define __CPP2RUST_STRING                                                      \
  template <class T, class A>                                                  \
  __CPP2RUST_REQUIRES(!is_same<T, char_traits<char>>::value ||                 \
                      !__cpp2rust_is_std_allocator<A>::value)                  \
  class basic_string<char, T, A>
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_STRING
#undef __CPP2RUST_CHAR
// Those of other types.
#define __CPP2RUST_CHAR Char
#define __CPP2RUST_TRAITS char_traits<Char>
#define __CPP2RUST_STRING                                                      \
  template <class Char, class A>                                               \
  __CPP2RUST_REQUIRES(!__CPP2RUST_HAS_STRING(Char))                            \
  class basic_string<Char, char_traits<Char>, A>
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_STRING
#undef __CPP2RUST_TRAITS
#define __CPP2RUST_ALLOCATOR allocator<Char>
#define __CPP2RUST_STRING                                                      \
  template <class Char, class T>                                               \
  __CPP2RUST_REQUIRES(!__CPP2RUST_HAS_STRING(Char) &&                          \
                      !is_same<T, char_traits<Char>>::value)                   \
  class basic_string<Char, T, allocator<Char>>
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_STRING
#undef __CPP2RUST_ALLOCATOR
#undef __CPP2RUST_CHAR
#undef __CPP2RUST_STREAMS
#undef __CPP2RUST_HAS_STRING
#undef __CPP2RUST_IS_CHAR8

#include_next <bits/basic_string.h>

#if __cplusplus < 202002L
namespace std {
// Has translation rules, unlike those of other allocators.
template <>
struct hash<basic_string<char>> : __str_hash_base<char, allocator<char>> {};
} // namespace std
#endif

// Not a system header, even if one includes it.
# 115 "bits/basic_string.h"
namespace std {
// T, once S is known.
template <class T, class S> struct __cpp2rust_dependent {
  typedef T type;
};
// Only a use instantiates the hash of std::string, and the strings.
#define __CPP2RUST_STRING_HASH(Parameters, C, Allocator)                       \
  Parameters struct hash<basic_string<C, char_traits<C>, Allocator>> {         \
    typedef size_t result_type;                                                \
    typedef basic_string<C, char_traits<C>, Allocator> argument_type;          \
    template <class S = string>                                                \
    size_t operator()(const argument_type &chars) const noexcept {             \
      const typename __cpp2rust_dependent<argument_type, S>::type &self =      \
          chars;                                                               \
      return hash<S>()(S(reinterpret_cast<const char *>(self.data()),          \
                         self.size() * sizeof(C)));                            \
    }                                                                          \
  }
// They are more specialized than those of the system.
#if __cplusplus >= 202002L
template <class A>
concept __cpp2rust_string_allocator = true;
#define __CPP2RUST_ANY_HASH(C)                                                 \
  __CPP2RUST_STRING_HASH(template <__cpp2rust_string_allocator A>, C, A)
template <class A>
concept __cpp2rust_other_allocator = !__cpp2rust_is_std_allocator<A>::value;
__CPP2RUST_STRING_HASH(template <__cpp2rust_other_allocator A>, char, A);
#else
#define __CPP2RUST_COMMA ,
#define __CPP2RUST_ANY_HASH(C)                                                 \
  __CPP2RUST_STRING_HASH(                                                      \
      template <template <class __CPP2RUST_COMMA class...> class A             \
                    __CPP2RUST_COMMA class... Ts>                              \
      ,                                                                        \
      C, A<C __CPP2RUST_COMMA Ts...>)
__CPP2RUST_ANY_HASH(char);
#endif
__CPP2RUST_ANY_HASH(wchar_t);
__CPP2RUST_ANY_HASH(char16_t);
__CPP2RUST_ANY_HASH(char32_t);
#ifdef _GLIBCXX_USE_CHAR8_T
__CPP2RUST_ANY_HASH(char8_t);
#endif
#undef __CPP2RUST_ANY_HASH
#undef __CPP2RUST_COMMA
#undef __CPP2RUST_STRING_HASH
#undef __CPP2RUST_REQUIRES
} // namespace std
#endif
