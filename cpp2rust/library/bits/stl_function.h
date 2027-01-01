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

// [depr.lib.binders], [depr.base], [depr.adaptors], [negators], which C++17
// and C++20 removed but libstdc++ has.
template <class F>
class binder1st : public unary_function<typename F::second_argument_type,
                                        typename F::result_type> {
public:
  binder1st(const F &f, const typename F::first_argument_type &x)
      : op(f), value(x) {}
  typename F::result_type
  operator()(const typename F::second_argument_type &x) const {
    return op(value, x);
  }
  typename F::result_type
  operator()(typename F::second_argument_type &x) const {
    return op(value, x);
  }

protected:
  F op;
  typename F::first_argument_type value;
};
template <class F, class T> binder1st<F> bind1st(const F &f, const T &x) {
  return binder1st<F>(f, typename F::first_argument_type(x));
}
template <class F>
class binder2nd : public unary_function<typename F::first_argument_type,
                                        typename F::result_type> {
public:
  binder2nd(const F &f, const typename F::second_argument_type &x)
      : op(f), value(x) {}
  typename F::result_type
  operator()(const typename F::first_argument_type &x) const {
    return op(x, value);
  }
  typename F::result_type operator()(typename F::first_argument_type &x) const {
    return op(x, value);
  }

protected:
  F op;
  typename F::second_argument_type value;
};
template <class F, class T> binder2nd<F> bind2nd(const F &f, const T &x) {
  return binder2nd<F>(f, typename F::second_argument_type(x));
}

template <class F>
class unary_negate : public unary_function<typename F::argument_type, bool> {
public:
  _GLIBCXX14_CONSTEXPR explicit unary_negate(const F &f) : f_(f) {}
  _GLIBCXX14_CONSTEXPR bool
  operator()(const typename F::argument_type &x) const {
    return !f_(x);
  }

private:
  F f_;
};
template <class F> _GLIBCXX14_CONSTEXPR unary_negate<F> not1(const F &f) {
  return unary_negate<F>(f);
}
template <class F>
class binary_negate
    : public binary_function<typename F::first_argument_type,
                             typename F::second_argument_type, bool> {
public:
  _GLIBCXX14_CONSTEXPR explicit binary_negate(const F &f) : f_(f) {}
  _GLIBCXX14_CONSTEXPR bool
  operator()(const typename F::first_argument_type &x,
             const typename F::second_argument_type &y) const {
    return !f_(x, y);
  }

private:
  F f_;
};
template <class F> _GLIBCXX14_CONSTEXPR binary_negate<F> not2(const F &f) {
  return binary_negate<F>(f);
}

template <class Arg, class R>
class pointer_to_unary_function : public unary_function<Arg, R> {
public:
  pointer_to_unary_function() {}
  explicit pointer_to_unary_function(R (*f)(Arg)) : f_(f) {}
  R operator()(Arg x) const { return f_(x); }

protected:
  R (*f_)(Arg);
};
template <class Arg, class R>
pointer_to_unary_function<Arg, R> ptr_fun(R (*f)(Arg)) {
  return pointer_to_unary_function<Arg, R>(f);
}
template <class Arg1, class Arg2, class R>
class pointer_to_binary_function : public binary_function<Arg1, Arg2, R> {
public:
  pointer_to_binary_function() {}
  explicit pointer_to_binary_function(R (*f)(Arg1, Arg2)) : f_(f) {}
  R operator()(Arg1 x, Arg2 y) const { return f_(x, y); }

protected:
  R (*f_)(Arg1, Arg2);
};
template <class Arg1, class Arg2, class R>
pointer_to_binary_function<Arg1, Arg2, R> ptr_fun(R (*f)(Arg1, Arg2)) {
  return pointer_to_binary_function<Arg1, Arg2, R>(f);
}

template <class R, class T> class mem_fun_t : public unary_function<T *, R> {
public:
  explicit mem_fun_t(R (T::*f)()) : f_(f) {}
  R operator()(T *object) const { return (object->*f_)(); }

private:
  R (T::*f_)();
};
template <class R, class T> mem_fun_t<R, T> mem_fun(R (T::*f)()) {
  return mem_fun_t<R, T>(f);
}
template <class R, class T> class mem_fun_ref_t : public unary_function<T, R> {
public:
  explicit mem_fun_ref_t(R (T::*f)()) : f_(f) {}
  R operator()(T &object) const { return (object.*f_)(); }

private:
  R (T::*f_)();
};
template <class R, class T> mem_fun_ref_t<R, T> mem_fun_ref(R (T::*f)()) {
  return mem_fun_ref_t<R, T>(f);
}
template <class R, class T, class Arg>
class mem_fun1_t : public binary_function<T *, Arg, R> {
public:
  explicit mem_fun1_t(R (T::*f)(Arg)) : f_(f) {}
  R operator()(T *object, Arg x) const { return (object->*f_)(x); }

private:
  R (T::*f_)(Arg);
};
template <class R, class T, class Arg>
mem_fun1_t<R, T, Arg> mem_fun(R (T::*f)(Arg)) {
  return mem_fun1_t<R, T, Arg>(f);
}
template <class R, class T, class Arg>
class mem_fun1_ref_t : public binary_function<T, Arg, R> {
public:
  explicit mem_fun1_ref_t(R (T::*f)(Arg)) : f_(f) {}
  R operator()(T &object, Arg x) const { return (object.*f_)(x); }

private:
  R (T::*f_)(Arg);
};
template <class R, class T, class Arg>
mem_fun1_ref_t<R, T, Arg> mem_fun_ref(R (T::*f)(Arg)) {
  return mem_fun1_ref_t<R, T, Arg>(f);
}

template <class R, class T>
class const_mem_fun_t : public unary_function<const T *, R> {
public:
  explicit const_mem_fun_t(R (T::*f)() const) : f_(f) {}
  R operator()(const T *object) const { return (object->*f_)(); }

private:
  R (T::*f_)() const;
};
template <class R, class T> const_mem_fun_t<R, T> mem_fun(R (T::*f)() const) {
  return const_mem_fun_t<R, T>(f);
}
template <class R, class T>
class const_mem_fun_ref_t : public unary_function<T, R> {
public:
  explicit const_mem_fun_ref_t(R (T::*f)() const) : f_(f) {}
  R operator()(const T &object) const { return (object.*f_)(); }

private:
  R (T::*f_)() const;
};
template <class R, class T>
const_mem_fun_ref_t<R, T> mem_fun_ref(R (T::*f)() const) {
  return const_mem_fun_ref_t<R, T>(f);
}
template <class R, class T, class Arg>
class const_mem_fun1_t : public binary_function<const T *, Arg, R> {
public:
  explicit const_mem_fun1_t(R (T::*f)(Arg) const) : f_(f) {}
  R operator()(const T *object, Arg x) const { return (object->*f_)(x); }

private:
  R (T::*f_)(Arg) const;
};
template <class R, class T, class Arg>
const_mem_fun1_t<R, T, Arg> mem_fun(R (T::*f)(Arg) const) {
  return const_mem_fun1_t<R, T, Arg>(f);
}
template <class R, class T, class Arg>
class const_mem_fun1_ref_t : public binary_function<T, Arg, R> {
public:
  explicit const_mem_fun1_ref_t(R (T::*f)(Arg) const) : f_(f) {}
  R operator()(const T &object, Arg x) const { return (object.*f_)(x); }

private:
  R (T::*f_)(Arg) const;
};
template <class R, class T, class Arg>
const_mem_fun1_ref_t<R, T, Arg> mem_fun_ref(R (T::*f)(Arg) const) {
  return const_mem_fun1_ref_t<R, T, Arg>(f);
}
} // namespace std

#endif
