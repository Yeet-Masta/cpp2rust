// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [smartptr.adapt].
#ifndef _GLIBCXX_OUT_PTR_H
#define _GLIBCXX_OUT_PTR_H 1

#include <bits/shared_ptr.h>
#include <tuple>

// Not a system header, even if one includes it.
# 14 "bits/out_ptr.h"
namespace std {
template <class S, class P, class = void> struct __smart_element_pointer {
  typedef P type;
};
template <class S, class P>
struct __smart_element_pointer<S, P, __void_t<typename S::element_type>> {
  typedef typename S::element_type *type;
};
template <class S, class P, class = void>
struct __smart_pointer : __smart_element_pointer<S, P> {};
template <class S, class P>
struct __smart_pointer<S, P, __void_t<typename S::pointer>> {
  typedef typename S::pointer type;
};

template <class T, class P> struct __smart_pointer<T *, P, void> {
  typedef T *type;
};

// Sets a smart pointer to what a function stores in a pointer.
template <class S, class P, class... Args> class out_ptr_t {
public:
  explicit out_ptr_t(S &smart, Args... args)
      : smart_(smart), args_(std::forward<Args>(args)...), pointer_() {
    if constexpr (requires { smart.reset(); }) {
      smart.reset();
    } else {
      smart = S();
    }
  }
  out_ptr_t(const out_ptr_t &) = delete;
  ~out_ptr_t() {
    if (pointer_ != nullptr) {
      std::apply(
          [this](auto &&...args) {
            __store_pointer(smart_, pointer_, args...);
          },
          args_);
    }
  }
  operator P *() const noexcept { return std::addressof(pointer_); }
  operator void **() const noexcept
    requires(!is_same_v<P, void *>)
  {
    return reinterpret_cast<void **>(std::addressof(pointer_));
  }

private:
  S &smart_;
  tuple<Args...> args_;
  mutable P pointer_;
};

template <class S, class P, class... Args>
void __store_pointer(S &smart, P pointer, Args &...args) {
  typedef typename __smart_pointer<S, P>::type to;
  if constexpr (requires {
                  smart.reset(static_cast<to>(pointer),
                              std::forward<Args>(args)...);
                }) {
    smart.reset(static_cast<to>(pointer), std::forward<Args>(args)...);
  } else {
    smart = S(static_cast<to>(pointer), std::forward<Args>(args)...);
  }
}

template <class S, class P, class... Args> class inout_ptr_t {
public:
  explicit inout_ptr_t(S &smart, Args... args)
      : smart_(smart), args_(std::forward<Args>(args)...), pointer_() {
    if constexpr (is_pointer_v<S>) {
      pointer_ = smart;
      smart = nullptr;
    } else {
      pointer_ = smart.release();
    }
  }
  inout_ptr_t(const inout_ptr_t &) = delete;
  ~inout_ptr_t() {
    if (pointer_ != nullptr) {
      std::apply(
          [this](auto &&...args) {
            __store_pointer(smart_, pointer_, args...);
          },
          args_);
    }
  }
  operator P *() const noexcept { return std::addressof(pointer_); }
  operator void **() const noexcept
    requires(!is_same_v<P, void *>)
  {
    return reinterpret_cast<void **>(std::addressof(pointer_));
  }

private:
  S &smart_;
  tuple<Args...> args_;
  mutable P pointer_;
};

template <class P = void, class S, class... Args>
auto out_ptr(S &smart, Args &&...args) {
  typedef conditional_t<is_void_v<P>, __smart_pointer<S, P>, type_identity<P>>
      pointer;
  return out_ptr_t<S, typename pointer::type, Args &&...>(
      smart, std::forward<Args>(args)...);
}
template <class P = void, class S, class... Args>
auto inout_ptr(S &smart, Args &&...args) {
  typedef conditional_t<is_void_v<P>, __smart_pointer<S, P>, type_identity<P>>
      pointer;
  return inout_ptr_t<S, typename pointer::type, Args &&...>(
      smart, std::forward<Args>(args)...);
}
} // namespace std
#endif
