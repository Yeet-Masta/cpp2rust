// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of the Itanium C++ ABI that programs call.
#ifndef CPP2RUST_LIBRARY_CXXABI_H
#define CPP2RUST_LIBRARY_CXXABI_H

#include <bits/cxxabi_forced.h>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <new>
#include <typeinfo>

// The functions of the runtime, for which there are rules. They return strings
// that are allocated, or null pointers: the declaration that a name stands for,
// and the name of the type of the exception that is handled.
#pragma GCC system_header
namespace __cxxabiv1 {
char *__cpp2rust_demangle(const char *name);
char *__cpp2rust_exception_type();
} // namespace __cxxabiv1

// Not a system header, even if one includes it.
# 27 "cxxabi.h"
namespace __cxxabiv1 {
typedef void (*__cxa_cdtor_type)(void *);

inline char *__cxa_demangle(const char *name, char *buffer, size_t *length,
                            int *status) {
  int unused;
  if (status == nullptr) {
    status = &unused;
  }
  if (name == nullptr || (buffer != nullptr && length == nullptr)) {
    *status = -3;
    return nullptr;
  }
  char *result = __cpp2rust_demangle(name);
  if (result == nullptr) {
    *status = -2;
    return nullptr;
  }
  *status = 0;
  const size_t size = std::strlen(result) + 1;
  if (buffer != nullptr && size <= *length) {
    std::strcpy(buffer, result);
    std::free(result);
    return buffer;
  }
  std::free(buffer);
  if (length != nullptr) {
    *length = size;
  }
  return result;
}

inline std::type_info *__cxa_current_exception_type() noexcept {
  struct Node {
    std::type_info info;
    Node *next;
  };
  static Node *first = nullptr;
  char *name = __cpp2rust_exception_type();
  if (name == nullptr) {
    return nullptr;
  }
  for (Node *node = first; node != nullptr; node = node->next) {
    if (std::strcmp(node->info.name(), name) == 0) {
      std::free(name);
      return &node->info;
    }
  }
  first = new Node{std::type_info(name), first};
  return &first->info;
}

[[noreturn]] inline void __cxa_bad_cast() { throw std::bad_cast(); }
[[noreturn]] inline void __cxa_bad_typeid() { throw std::bad_typeid(); }
[[noreturn]] inline void __cxa_throw_bad_array_new_length() {
  throw std::bad_array_new_length();
}
[[noreturn]] inline void __cxa_pure_virtual() { std::terminate(); }
[[noreturn]] inline void __cxa_deleted_virtual() { std::terminate(); }

// Arrays of objects, whose number is before them if there is padding.
inline void __cxa_vec_dtor(void *array, size_t count, size_t size,
                           __cxa_cdtor_type destructor) {
  if (destructor == nullptr) {
    return;
  }
  char *object = static_cast<char *>(array) + count * size;
  while (count != 0) {
    --count;
    object -= size;
    try {
      destructor(object);
    } catch (...) {
      // The others are destroyed, in the handler.
      while (count != 0) {
        --count;
        object -= size;
        destructor(object);
      }
      throw;
    }
  }
}

inline void __cxa_vec_cleanup(void *array, size_t count, size_t size,
                              __cxa_cdtor_type destructor) noexcept {
  __cxxabiv1::__cxa_vec_dtor(array, count, size, destructor);
}

inline void __cxa_vec_ctor(void *array, size_t count, size_t size,
                           __cxa_cdtor_type constructor,
                           __cxa_cdtor_type destructor) {
  char *object = static_cast<char *>(array);
  size_t i = 0;
  try {
    if (constructor != nullptr) {
      for (; i < count; ++i) {
        constructor(object);
        object += size;
      }
    }
  } catch (...) {
    __cxxabiv1::__cxa_vec_cleanup(array, i, size, destructor);
    throw;
  }
}

inline void __cxa_vec_cctor(void *to, void *from, size_t count, size_t size,
                            void (*constructor)(void *, void *),
                            __cxa_cdtor_type destructor) {
  char *object = static_cast<char *>(to);
  char *source = static_cast<char *>(from);
  size_t i = 0;
  try {
    if (constructor != nullptr) {
      for (; i < count; ++i) {
        constructor(object, source);
        object += size;
        source += size;
      }
    }
  } catch (...) {
    __cxxabiv1::__cxa_vec_cleanup(to, i, size, destructor);
    throw;
  }
}

inline size_t __cpp2rust_vec_size(size_t count, size_t size, size_t padding) {
  size_t total;
  if (__builtin_mul_overflow(count, size, &total) ||
      __builtin_add_overflow(total, padding, &total)) {
    __cxxabiv1::__cxa_throw_bad_array_new_length();
  }
  return total;
}

inline void *__cpp2rust_vec_construct(char *base, size_t count, size_t size,
                                      size_t padding,
                                      __cxa_cdtor_type constructor,
                                      __cxa_cdtor_type destructor) {
  if (padding != 0) {
    base += padding;
    reinterpret_cast<size_t *>(base)[-1] = count;
  }
  __cxxabiv1::__cxa_vec_ctor(base, count, size, constructor, destructor);
  return base;
}

inline void *__cxa_vec_new2(size_t count, size_t size, size_t padding,
                            __cxa_cdtor_type constructor,
                            __cxa_cdtor_type destructor,
                            void *(*allocate)(size_t),
                            void (*deallocate)(void *)) {
  const size_t total = __cxxabiv1::__cpp2rust_vec_size(count, size, padding);
  char *base = static_cast<char *>(allocate(total));
  if (base == nullptr) {
    return nullptr;
  }
  try {
    return __cxxabiv1::__cpp2rust_vec_construct(base, count, size, padding,
                                                constructor, destructor);
  } catch (...) {
    deallocate(base);
    throw;
  }
}

inline void *__cxa_vec_new3(size_t count, size_t size, size_t padding,
                            __cxa_cdtor_type constructor,
                            __cxa_cdtor_type destructor,
                            void *(*allocate)(size_t),
                            void (*deallocate)(void *, size_t)) {
  const size_t total = __cxxabiv1::__cpp2rust_vec_size(count, size, padding);
  char *base = static_cast<char *>(allocate(total));
  if (base == nullptr) {
    return nullptr;
  }
  try {
    return __cxxabiv1::__cpp2rust_vec_construct(base, count, size, padding,
                                                constructor, destructor);
  } catch (...) {
    deallocate(base, total);
    throw;
  }
}

inline void *__cxa_vec_new(size_t count, size_t size, size_t padding,
                           __cxa_cdtor_type constructor,
                           __cxa_cdtor_type destructor) {
  return __cxxabiv1::__cxa_vec_new2(count, size, padding, constructor,
                                    destructor, &::operator new[],
                                    &::operator delete[]);
}

inline void __cxa_vec_delete3(void *array, size_t size, size_t padding,
                              __cxa_cdtor_type destructor,
                              void (*deallocate)(void *, size_t)) {
  if (array == nullptr) {
    return;
  }
  if (padding == 0) {
    deallocate(array, 0);
    return;
  }
  const size_t count = static_cast<size_t *>(array)[-1];
  void *base = static_cast<char *>(array) - padding;
  try {
    __cxxabiv1::__cxa_vec_dtor(array, count, size, destructor);
  } catch (...) {
    deallocate(base, count * size + padding);
    throw;
  }
  deallocate(base, count * size + padding);
}

inline void __cxa_vec_delete2(void *array, size_t size, size_t padding,
                              __cxa_cdtor_type destructor,
                              void (*deallocate)(void *)) {
  if (array == nullptr) {
    return;
  }
  if (padding == 0) {
    deallocate(array);
    return;
  }
  const size_t count = static_cast<size_t *>(array)[-1];
  void *base = static_cast<char *>(array) - padding;
  try {
    __cxxabiv1::__cxa_vec_dtor(array, count, size, destructor);
  } catch (...) {
    deallocate(base);
    throw;
  }
  deallocate(base);
}

inline void __cxa_vec_delete(void *array, size_t size, size_t padding,
                             __cxa_cdtor_type destructor) {
  __cxxabiv1::__cxa_vec_delete2(array, size, padding, destructor,
                                &::operator delete[]);
}
} // namespace __cxxabiv1
namespace abi = __cxxabiv1;

namespace __gnu_cxx {
class recursive_init_error : public std::exception {
public:
  const char *what() const noexcept override { return "recursive_init_error"; }
};
} // namespace __gnu_cxx
#endif
