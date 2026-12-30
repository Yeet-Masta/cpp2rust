// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [func.require]: std::__invoke, which the library calls.
#ifndef _GLIBCXX_INVOKE_H
#define _GLIBCXX_INVOKE_H 1

#include <bits/move.h>
#include <type_traits>

// Not a system header, even if one includes it.
# 14 "bits/invoke.h"
namespace std {
template <class R, class F, class T, class... Args>
constexpr R __cpp2rust_invoke_memfun_ref(F &&f, T &&object, Args &&...args) {
  return (static_cast<typename __inv_unwrap<T>::type &&>(object).*
          f)(std::forward<Args>(args)...);
}
template <class R, class F, class T, class... Args>
constexpr R __cpp2rust_invoke_memfun_deref(F &&f, T &&object, Args &&...args) {
  return ((*std::forward<T>(object)).*f)(std::forward<Args>(args)...);
}
template <class R, class F, class T>
constexpr R __cpp2rust_invoke_memobj_ref(F &&f, T &&object) {
  return static_cast<typename __inv_unwrap<T>::type &&>(object).*f;
}
template <class R, class F, class T>
constexpr R __cpp2rust_invoke_memobj_deref(F &&f, T &&object) {
  return (*std::forward<T>(object)).*f;
}

template <class F, class... Args>
constexpr typename __invoke_result<F, Args...>::type
__invoke(F &&f,
         Args &&...args) noexcept(__is_nothrow_invocable<F, Args...>::value) {
  typedef typename __invoke_result<F, Args...>::type Result;
  typedef typename __invoke_result<F, Args...>::__invoke_type Kind;
  if constexpr (is_same<Kind, __invoke_other>::value) {
    return std::forward<F>(f)(std::forward<Args>(args)...);
  } else if constexpr (is_same<Kind, __invoke_memfun_ref>::value) {
    return std::__cpp2rust_invoke_memfun_ref<Result>(
        std::forward<F>(f), std::forward<Args>(args)...);
  } else if constexpr (is_same<Kind, __invoke_memfun_deref>::value) {
    return std::__cpp2rust_invoke_memfun_deref<Result>(
        std::forward<F>(f), std::forward<Args>(args)...);
  } else if constexpr (is_same<Kind, __invoke_memobj_ref>::value) {
    return std::__cpp2rust_invoke_memobj_ref<Result>(
        std::forward<F>(f), std::forward<Args>(args)...);
  } else {
    return std::__cpp2rust_invoke_memobj_deref<Result>(
        std::forward<F>(f), std::forward<Args>(args)...);
  }
}

template <class R, class F, class... Args>
constexpr typename enable_if<
    is_void<R>::value ||
        is_convertible<typename __invoke_result<F, Args...>::type, R>::value,
    R>::type
__invoke_r(F &&f, Args &&...args) {
  if constexpr (is_void<R>::value) {
    std::__invoke(std::forward<F>(f), std::forward<Args>(args)...);
  } else {
    return std::__invoke(std::forward<F>(f), std::forward<Args>(args)...);
  }
}
} // namespace std

#endif
