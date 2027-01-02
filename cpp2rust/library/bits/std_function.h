// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [func.wrap.func]: std::function owns a copy of the callable object, behind a
// class with a virtual function that calls it.
#ifndef _GLIBCXX_STD_FUNCTION_H
#define _GLIBCXX_STD_FUNCTION_H 1

#include <bits/functexcept.h>
#include <bits/invoke.h>
#include <bits/refwrap.h>
#include <exception>
#include <new>
#include <typeinfo>

// Not a system header, even if one includes it.
# 19 "bits/std_function.h"
namespace std {
class bad_function_call : public exception {
public:
  const char *what() const noexcept override { return "bad_function_call"; }
};

template <class Signature> class function;

// How a call passes on an argument.
template <class T>
using __cpp2rust_passed_t = __conditional_t<is_scalar<T>::value, T, T &&>;

template <class R, class... Args> class __cpp2rust_callable_base {
public:
  virtual ~__cpp2rust_callable_base() {}
  virtual R call(__cpp2rust_passed_t<Args>... args) = 0;
  virtual __cpp2rust_callable_base *clone() const = 0;
  virtual const type_info &type() const noexcept = 0;
};

template <class F, class R, class... Args>
class __cpp2rust_callable : public __cpp2rust_callable_base<R, Args...> {
public:
  explicit __cpp2rust_callable(const F &f) : f_(f) {}
  explicit __cpp2rust_callable(F &&f) : f_(std::move(f)) {}
  R call(__cpp2rust_passed_t<Args>... args) override {
    if constexpr (is_member_pointer<F>::value) {
      return std::__invoke(f_, std::forward<Args>(args)...);
    } else {
      return f_(std::forward<Args>(args)...);
    }
  }
  __cpp2rust_callable_base<R, Args...> *clone() const override {
    return new __cpp2rust_callable(f_);
  }
  const type_info &type() const noexcept override { return typeid(F); }
  F *object() noexcept { return &f_; }

private:
  F f_;
};

template <class R, class, class F, class... Args>
struct __cpp2rust_is_callable : false_type {};
template <class R, class F, class... Args>
struct __cpp2rust_is_callable<
    R, __void_t<typename __invoke_result<F, Args...>::type>, F, Args...>
    : integral_constant<
          bool, is_void<R>::value ||
                    is_convertible<typename __invoke_result<F, Args...>::type,
                                   R>::value> {};

template <class R, class... Args> class function<R(Args...)> {
  template <class F>
  using enable_callable = typename enable_if<
      !is_same<typename decay<F>::type, function>::value &&
          __cpp2rust_is_callable<R, void, typename decay<F>::type &,
                                 Args...>::value,
      int>::type;

public:
  typedef function __cpp2rust_moves_into_variant; // See <variant>.
  typedef R result_type;

  function() noexcept : callable_(nullptr) {}
  function(nullptr_t) noexcept : callable_(nullptr) {}
  function(const function &other) : callable_(nullptr) {
    if (other.callable_ != nullptr) {
      callable_ = other.callable_->clone();
    }
  }
  function(function &&other) noexcept : callable_(other.callable_) {
    other.callable_ = nullptr;
  }
  template <class F, enable_callable<F> = 0>
  function(F &&f) : callable_(make(std::forward<F>(f))) {}
  ~function() { delete callable_; }

  function &operator=(const function &other) {
    if (this != &other) {
      __cpp2rust_callable_base<R, Args...> *callable =
          other.callable_ == nullptr ? nullptr : other.callable_->clone();
      delete callable_;
      callable_ = callable;
    }
    return *this;
  }
  function &operator=(function &&other) noexcept {
    if (this != &other) {
      delete callable_;
      callable_ = other.callable_;
      other.callable_ = nullptr;
    }
    return *this;
  }
  function &operator=(nullptr_t) noexcept {
    delete callable_;
    callable_ = nullptr;
    return *this;
  }
  template <class F, enable_callable<F> = 0> function &operator=(F &&f) {
    __cpp2rust_callable_base<R, Args...> *callable = make(std::forward<F>(f));
    delete callable_;
    callable_ = callable;
    return *this;
  }

  void swap(function &other) noexcept {
    __cpp2rust_callable_base<R, Args...> *callable = callable_;
    callable_ = other.callable_;
    other.callable_ = callable;
  }
  explicit operator bool() const noexcept { return callable_ != nullptr; }
  R operator()(Args... args) const {
    if (callable_ == nullptr) {
      __throw_bad_function_call();
    }
    return callable_->call(std::forward<Args>(args)...);
  }

  const type_info &target_type() const noexcept {
    return callable_ == nullptr ? typeid(void) : callable_->type();
  }
  template <class F> F *target() noexcept {
    if constexpr (is_object<F>::value) {
      typedef __cpp2rust_callable<F, R, Args...> callable;
      if (auto *found = dynamic_cast<callable *>(callable_)) {
        return found->object();
      }
    }
    return nullptr;
  }
  template <class F> const F *target() const noexcept {
    return const_cast<function *>(this)->template target<F>();
  }

private:
  // A null pointer makes an empty function.
  template <class F> static __cpp2rust_callable_base<R, Args...> *make(F &&f) {
    typedef typename decay<F>::type callable;
    if constexpr (!is_function<typename remove_reference<F>::type>::value &&
                  (is_pointer<callable>::value ||
                   is_member_pointer<callable>::value)) {
      if (f == nullptr) {
        return nullptr;
      }
    }
    return new __cpp2rust_callable<callable, R, Args...>(std::forward<F>(f));
  }

  __cpp2rust_callable_base<R, Args...> *callable_;
};

// Used by <future>.
template <class F>
struct __is_location_invariant : is_trivially_copyable<F>::type {};

#if __cpp_deduction_guides >= 201606
template <class> struct __function_guide_helper {};
template <class R, class F, bool N, class... Args>
struct __function_guide_helper<R (F::*)(Args...) noexcept(N)> {
  using type = R(Args...);
};
template <class R, class F, bool N, class... Args>
struct __function_guide_helper<R (F::*)(Args...) const noexcept(N)> {
  using type = R(Args...);
};
template <class F, class Operator>
using __function_guide_t = typename __function_guide_helper<Operator>::type;
template <class R, class... Args>
function(R (*)(Args...)) -> function<R(Args...)>;
template <class F, class S = typename __function_guide_helper<
                       decltype(&F::operator())>::type>
function(F) -> function<S>;
#endif

template <class R, class... Args>
bool operator==(const function<R(Args...)> &f, nullptr_t) noexcept {
  return !static_cast<bool>(f);
}
#if __cplusplus < 202002L
template <class R, class... Args>
bool operator!=(const function<R(Args...)> &f, nullptr_t) noexcept {
  return static_cast<bool>(f);
}
#endif
template <class R, class... Args>
void swap(function<R(Args...)> &a, function<R(Args...)> &b) noexcept {
  a.swap(b);
}
} // namespace std

#endif
