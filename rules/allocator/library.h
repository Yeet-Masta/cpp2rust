// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::allocator that have no translation rule, which C++20 removed;
// see rules/algorithm/library.h.
#include <functional>
#include <memory>
#include <new>
#include <type_traits>
#include <utility>

#if __cplusplus <= 201703L
template <class T>
T *allocator_allocate(std::allocator<T> &self, size_t n, const void *) {
  return self.allocate(n);
}
template <class T> size_t allocator_max_size(const std::allocator<T> &) {
  return static_cast<size_t>(-1) / 2 / sizeof(T);
}
template <class T>
typename std::enable_if<!std::is_const<T>::value, T *>::type
allocator_address(const std::allocator<T> &, T &object) {
  return std::addressof(object);
}
template <class T>
const T *allocator_address(const std::allocator<T> &, const T &object) {
  return std::addressof(object);
}
template <class T, class U, class... Args>
void allocator_construct(std::allocator<T> &, U *object, Args &&...args) {
  ::new ((void *)object) U(std::forward<Args>(args)...);
}
template <class T, class U>
void allocator_destroy(std::allocator<T> &, U *object) {
  object->~U();
}
#endif

// More than the address space holds can't be allocated.
template <class T>
T *throwing_allocator_allocate(std::allocator<T> &self, size_t n
#if __cplusplus <= 201703L
                               ,
                               const void * = nullptr
#endif
) {
  if (n > static_cast<size_t>(__PTRDIFF_MAX__) / sizeof(T)) {
    throw std::bad_array_new_length();
  }
  if (n > (size_t(1) << 47) / sizeof(T)) {
    std::__throw_bad_alloc();
  }
  return self.allocate(n);
}
