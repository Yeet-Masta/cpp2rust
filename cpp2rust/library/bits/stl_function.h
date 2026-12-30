// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [function.objects]: the function objects for operators. The header of
// libstdc++ that it replaces also declares helpers of its containers.
#ifndef _STL_FUNCTION_H
#define _STL_FUNCTION_H 1

#if __cplusplus > 201103L
#include <bits/move.h>
#endif

// Not a system header, even if one includes it.
# 16 "bits/stl_function.h"
namespace std {
template <class Arg, class Result> struct unary_function {
  typedef Arg argument_type;
  typedef Result result_type;
};

template <class Arg1, class Arg2, class Result> struct binary_function {
  typedef Arg1 first_argument_type;
  typedef Arg2 second_argument_type;
  typedef Result result_type;
};

struct __is_transparent;

template <class T = void> struct plus;
template <class T = void> struct minus;
template <class T = void> struct multiplies;
template <class T = void> struct divides;
template <class T = void> struct modulus;
template <class T = void> struct bit_and;
template <class T = void> struct bit_or;
template <class T = void> struct bit_xor;
template <class T = void> struct equal_to;
template <class T = void> struct not_equal_to;
template <class T = void> struct greater;
template <class T = void> struct less;
template <class T = void> struct greater_equal;
template <class T = void> struct less_equal;
template <class T = void> struct logical_and;
template <class T = void> struct logical_or;
template <class T = void> struct negate;
template <class T = void> struct logical_not;
template <class T = void> struct bit_not;

template <class T> struct plus {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a + b;
  }
};

template <class T> struct minus {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a - b;
  }
};

template <class T> struct multiplies {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a * b;
  }
};

template <class T> struct divides {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a / b;
  }
};

template <class T> struct modulus {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a % b;
  }
};

template <class T> struct bit_and {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a & b;
  }
};

template <class T> struct bit_or {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a | b;
  }
};

template <class T> struct bit_xor {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a, const T &b) const {
    return a ^ b;
  }
};

template <class T> struct equal_to {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a == b;
  }
};

template <class T> struct not_equal_to {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a != b;
  }
};

template <class T> struct greater {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a > b;
  }
};

template <class T> struct less {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a < b;
  }
};

template <class T> struct greater_equal {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a >= b;
  }
};

template <class T> struct less_equal {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a <= b;
  }
};

template <class T> struct logical_and {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a && b;
  }
};

template <class T> struct logical_or {
  typedef T first_argument_type;
  typedef T second_argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a, const T &b) const {
    return a || b;
  }
};

template <class T> struct negate {
  typedef T argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a) const { return -a; }
};

template <class T> struct logical_not {
  typedef T argument_type;
  typedef bool result_type;
  _GLIBCXX14_CONSTEXPR bool operator()(const T &a) const { return !a; }
};

template <class T> struct bit_not {
  typedef T argument_type;
  typedef T result_type;
  _GLIBCXX14_CONSTEXPR T operator()(const T &a) const { return ~a; }
};

#if __cplusplus > 201103L
template <> struct plus<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) + std::forward<U>(b)) {
    return std::forward<T>(a) + std::forward<U>(b);
  }
};

template <> struct minus<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) - std::forward<U>(b)) {
    return std::forward<T>(a) - std::forward<U>(b);
  }
};

template <> struct multiplies<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) * std::forward<U>(b)) {
    return std::forward<T>(a) * std::forward<U>(b);
  }
};

template <> struct divides<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) / std::forward<U>(b)) {
    return std::forward<T>(a) / std::forward<U>(b);
  }
};

template <> struct modulus<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) % std::forward<U>(b)) {
    return std::forward<T>(a) % std::forward<U>(b);
  }
};

template <> struct bit_and<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) & std::forward<U>(b)) {
    return std::forward<T>(a) & std::forward<U>(b);
  }
};

template <> struct bit_or<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) | std::forward<U>(b)) {
    return std::forward<T>(a) | std::forward<U>(b);
  }
};

template <> struct bit_xor<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) ^ std::forward<U>(b)) {
    return std::forward<T>(a) ^ std::forward<U>(b);
  }
};

template <> struct equal_to<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) == std::forward<U>(b)) {
    return std::forward<T>(a) == std::forward<U>(b);
  }
};

template <> struct not_equal_to<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) != std::forward<U>(b)) {
    return std::forward<T>(a) != std::forward<U>(b);
  }
};

template <> struct greater<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) > std::forward<U>(b)) {
    return std::forward<T>(a) > std::forward<U>(b);
  }
};

template <> struct less<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) < std::forward<U>(b)) {
    return std::forward<T>(a) < std::forward<U>(b);
  }
};

template <> struct greater_equal<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) >= std::forward<U>(b)) {
    return std::forward<T>(a) >= std::forward<U>(b);
  }
};

template <> struct less_equal<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) <= std::forward<U>(b)) {
    return std::forward<T>(a) <= std::forward<U>(b);
  }
};

template <> struct logical_and<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) && std::forward<U>(b)) {
    return std::forward<T>(a) && std::forward<U>(b);
  }
};

template <> struct logical_or<void> {
  typedef __is_transparent is_transparent;
  template <class T, class U>
  constexpr auto operator()(T &&a, U &&b) const
      -> decltype(std::forward<T>(a) || std::forward<U>(b)) {
    return std::forward<T>(a) || std::forward<U>(b);
  }
};

template <> struct negate<void> {
  typedef __is_transparent is_transparent;
  template <class T>
  constexpr auto operator()(T &&a) const -> decltype(-std::forward<T>(a)) {
    return -std::forward<T>(a);
  }
};

template <> struct logical_not<void> {
  typedef __is_transparent is_transparent;
  template <class T>
  constexpr auto operator()(T &&a) const -> decltype(!std::forward<T>(a)) {
    return !std::forward<T>(a);
  }
};

template <> struct bit_not<void> {
  typedef __is_transparent is_transparent;
  template <class T>
  constexpr auto operator()(T &&a) const -> decltype(~std::forward<T>(a)) {
    return ~std::forward<T>(a);
  }
};

#endif

// The helpers of the containers of libstdc++.
template <class T> struct _Identity {
  T &operator()(T &x) const { return x; }
  const T &operator()(const T &x) const { return x; }
};
template <class T> struct _Identity<const T> : _Identity<T> {};

template <class Pair> struct _Select1st {
  typename Pair::first_type &operator()(Pair &x) const { return x.first; }
  const typename Pair::first_type &operator()(const Pair &x) const {
    return x.first;
  }
};

template <class Pair> struct _Select2nd {
  typename Pair::second_type &operator()(Pair &x) const { return x.second; }
  const typename Pair::second_type &operator()(const Pair &x) const {
    return x.second;
  }
};

#if __cplusplus >= 201402L
template <class Func, class Sfinae, class = __void_t<>>
struct __has_is_transparent {};

template <class Func, class Sfinae>
struct __has_is_transparent<Func, Sfinae,
                            __void_t<typename Func::is_transparent>> {
  typedef void type;
};

template <class Func, class Sfinae>
using __has_is_transparent_t =
    typename __has_is_transparent<Func, Sfinae>::type;
#endif
} // namespace std

#endif
