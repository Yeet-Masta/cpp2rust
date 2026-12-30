// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [except.nested].
#ifndef _GLIBCXX_NESTED_EXCEPTION_H
#define _GLIBCXX_NESTED_EXCEPTION_H 1

#if __cplusplus >= 201103L
#include <bits/exception_ptr.h>
#include <bits/move.h>
#include <type_traits>

// Not a system header, even if one includes it.
# 16 "bits/nested_exception.h"
namespace std {
class nested_exception {
public:
  nested_exception() noexcept : __ptr(current_exception()) {}
  nested_exception(const nested_exception &) noexcept = default;
  nested_exception &operator=(const nested_exception &) noexcept = default;
  virtual ~nested_exception() noexcept {}
  [[noreturn]] void rethrow_nested() const {
    if (!__ptr) {
      terminate();
    }
    rethrow_exception(__ptr);
  }
  exception_ptr nested_ptr() const noexcept { return __ptr; }

private:
  exception_ptr __ptr;
};

template <class T> struct __with_nested : public T, public nested_exception {
  explicit __with_nested(const T &object) : T(object) {}
  explicit __with_nested(T &&object) : T(static_cast<T &&>(object)) {}
};

template <class T> [[noreturn]] void __throw_nested(T &&object, true_type) {
  throw __with_nested<__decay_t<T>>(std::forward<T>(object));
}
template <class T> [[noreturn]] void __throw_nested(T &&object, false_type) {
  throw std::forward<T>(object);
}

template <class T> [[noreturn]] void throw_with_nested(T &&object) {
  typedef __decay_t<T> U;
  std::__throw_nested(std::forward<T>(object),
                      __bool_constant<__is_class(U) && !__is_final(U) &&
                                      !__is_base_of(nested_exception, U)>());
}

template <class E> void __rethrow_nested(const E &object, true_type) {
  const nested_exception *nested =
      dynamic_cast<const nested_exception *>(std::addressof(object));
  if (nested != nullptr && nested->nested_ptr()) {
    nested->rethrow_nested();
  }
}
template <class E> void __rethrow_nested(const E &, false_type) {}

template <class E> void rethrow_if_nested(const E &object) {
  std::__rethrow_nested(
      object,
      __bool_constant<__is_polymorphic(E) &&
                      (!__is_base_of(nested_exception, E) ||
                       is_convertible<E *, nested_exception *>::value)>());
}
} // namespace std
#endif
#endif
