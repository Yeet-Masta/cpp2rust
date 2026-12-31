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
#include <bits/cpp2rust_allocator.h>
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
#define __CPP2RUST_REQUIRES                                                    \
  requires(!is_same_v<T, char_traits<char>> ||                                 \
           !__cpp2rust_is_std_allocator<A>::value)
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_REQUIRES
#undef __CPP2RUST_CHAR
#elif __cplusplus >= 201703L
// There are no constraints for the other allocators.
#define __CPP2RUST_CHAR char
#define __CPP2RUST_PMR
#include <bits/cpp2rust_basic_string.h>
#undef __CPP2RUST_PMR
#undef __CPP2RUST_CHAR
#endif

#include_next <bits/basic_string.h>

// Not a system header, even if one includes it.
# 66 "bits/basic_string.h"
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
#if __cplusplus >= 202002L
template <class A>
concept __cpp2rust_string_allocator = true;
#define __CPP2RUST_ANY_HASH(C)                                                 \
  __CPP2RUST_STRING_HASH(template <__cpp2rust_string_allocator A>, C, A)
template <class A>
concept __cpp2rust_other_allocator = !__cpp2rust_is_std_allocator<A>::value;
__CPP2RUST_STRING_HASH(template <__cpp2rust_other_allocator A>, char, A);
#else
#define __CPP2RUST_ANY_HASH(C)                                                 \
  __CPP2RUST_STRING_HASH(template <>, C, allocator<C>)
#endif
__CPP2RUST_ANY_HASH(wchar_t);
__CPP2RUST_ANY_HASH(char16_t);
__CPP2RUST_ANY_HASH(char32_t);
#ifdef _GLIBCXX_USE_CHAR8_T
__CPP2RUST_ANY_HASH(char8_t);
#endif
#if __cplusplus >= 201703L && __cplusplus < 202002L
#define __CPP2RUST_PMR_HASH(C)                                                 \
  __CPP2RUST_STRING_HASH(template <>, C, pmr::polymorphic_allocator<C>)
__CPP2RUST_PMR_HASH(char);
__CPP2RUST_PMR_HASH(wchar_t);
__CPP2RUST_PMR_HASH(char16_t);
__CPP2RUST_PMR_HASH(char32_t);
#undef __CPP2RUST_PMR_HASH
#endif
#undef __CPP2RUST_ANY_HASH
#undef __CPP2RUST_STRING_HASH
} // namespace std
#endif
