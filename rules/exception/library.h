// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of <exception> that have no translation rule; see
// rules/algorithm/library.h. The throwing_ ones replace those that have a rule
// in a program that catches exceptions.
#include <any>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <functional>
#include <new>
#include <optional>
#include <stdexcept>
#include <typeinfo>
#include <variant>

template <class E> std::exception_ptr make_exception_ptr(E object) noexcept {
  try {
    throw object;
  } catch (...) {
    return std::current_exception();
  }
}

template <class = void>
void exception_ptr_std_swap(std::exception_ptr &a, std::exception_ptr &b) {
  std::exception_ptr old = a;
  a = b;
  b = old;
}
template <class = void>
void exception_ptr_swap(std::exception_ptr &a, std::exception_ptr &b) {
  std::exception_ptr old = a;
  a = b;
  b = old;
}

// The object that a typeid is translated to, for the name of a type. It is null
// if the object whose type is asked for is that of a null pointer.
template <class = void> const std::type_info &type_info_of(const char *name) {
  struct Node {
    std::type_info info;
    Node *next;
  };
  static Node *first = nullptr;
  if (name == nullptr) {
    std::__throw_bad_typeid();
  }
  for (Node *node = first; node != nullptr; node = node->next) {
    if (strcmp(node->info.name(), name) == 0) {
      return node->info;
    }
  }
  first = new Node{std::type_info(name), first};
  return first->info;
}

template <class T, class U> T dynamic_cast_or_throw(U &object) {
  if (auto *p =
          dynamic_cast<typename std::remove_reference<T>::type *>(&object)) {
    return static_cast<T>(*p);
  }
  std::__throw_bad_cast();
}

template <class = void>
[[noreturn]] void throwing___throw_logic_error(const char *what) {
  throw std::logic_error(what);
}
template <class = void>
[[noreturn]] void throwing___throw_domain_error(const char *what) {
  throw std::domain_error(what);
}
template <class = void>
[[noreturn]] void throwing___throw_invalid_argument(const char *what) {
  throw std::invalid_argument(what);
}
template <class = void>
[[noreturn]] void throwing___throw_length_error(const char *what) {
  throw std::length_error(what);
}
template <class = void>
[[noreturn]] void throwing___throw_out_of_range(const char *what) {
  throw std::out_of_range(what);
}
template <class = void>
[[noreturn]] void throwing___throw_runtime_error(const char *what) {
  throw std::runtime_error(what);
}
template <class = void>
[[noreturn]] void throwing___throw_range_error(const char *what) {
  throw std::range_error(what);
}
template <class = void>
[[noreturn]] void throwing___throw_overflow_error(const char *what) {
  throw std::overflow_error(what);
}
template <class = void>
[[noreturn]] void throwing___throw_underflow_error(const char *what) {
  throw std::underflow_error(what);
}
template <class = void> [[noreturn]] void throwing___throw_bad_exception() {
  throw std::bad_exception();
}
template <class = void> [[noreturn]] void throwing___throw_bad_alloc() {
  throw std::bad_alloc();
}
template <class = void>
[[noreturn]] void throwing___throw_bad_array_new_length() {
  throw std::bad_array_new_length();
}
// The length of an array of T that is allocated.
template <class T> size_t checked_array_size(size_t n) {
  if (n > static_cast<size_t>(__PTRDIFF_MAX__) / sizeof(T)) {
    throwing___throw_bad_array_new_length();
  }
  if (n * sizeof(T) >> 47 != 0) {
    throwing___throw_bad_alloc();
  }
  return n;
}

// [new.delete.single]
template <class = void> void *throwing_operator_New(size_t size) {
  while (true) {
    void *p = size >> 47 == 0 ? std::malloc(size != 0 ? size : 1) : nullptr;
    if (p != nullptr) {
      return p;
    }
    std::new_handler handler = std::get_new_handler();
    if (handler == nullptr) {
      throwing___throw_bad_alloc();
    }
    handler();
  }
}
template <class = void> void *throwing_operator_Array_New(size_t size) {
  return throwing_operator_New(size);
}

template <class = void> [[noreturn]] void throwing___throw_bad_cast() {
  throw std::bad_cast();
}
template <class = void> [[noreturn]] void throwing___throw_bad_typeid() {
  throw std::bad_typeid();
}
template <class = void> [[noreturn]] void throwing___throw_bad_function_call() {
  throw std::bad_function_call();
}
#if __cplusplus >= 201703L
template <class = void>
[[noreturn]] void throwing___throw_bad_optional_access() {
  throw std::bad_optional_access();
}
template <class = void>
[[noreturn]] void throwing___throw_bad_variant_access() {
  throw std::bad_variant_access();
}
template <class = void> [[noreturn]] void throwing___throw_bad_any_cast() {
  throw std::bad_any_cast();
}
#endif
