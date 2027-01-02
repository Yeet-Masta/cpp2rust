// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::allocator_traits that have no translation rule; see
// rules/algorithm/library.h.
#include <memory>
#include <new>
#include <type_traits>
#include <utility>

template <class A>
typename std::allocator_traits<A>::pointer
allocator_traits_allocate(A &allocator,
                          typename std::allocator_traits<A>::size_type size) {
  return allocator.allocate(size);
}

template <class A>
auto __allocator_allocate(
    int, A &allocator, typename std::allocator_traits<A>::size_type size,
    typename std::allocator_traits<A>::const_void_pointer hint)
    -> decltype(allocator.allocate(size, hint)) {
  return allocator.allocate(size, hint);
}
template <class A>
typename std::allocator_traits<A>::pointer
__allocator_allocate(long, A &allocator,
                     typename std::allocator_traits<A>::size_type size,
                     typename std::allocator_traits<A>::const_void_pointer) {
  return allocator.allocate(size);
}
template <class A>
typename std::allocator_traits<A>::pointer allocator_traits_allocate(
    A &allocator, typename std::allocator_traits<A>::size_type size,
    typename std::allocator_traits<A>::const_void_pointer hint) {
  return __allocator_allocate(0, allocator, size, hint);
}

template <class A>
void allocator_traits_deallocate(
    A &allocator, typename std::allocator_traits<A>::pointer pointer,
    typename std::allocator_traits<A>::size_type size) {
  allocator.deallocate(pointer, size);
}

template <class A, class T, class... Args>
auto __allocator_construct(int, A &allocator, T *object, Args &&...args)
    -> decltype(allocator.construct(object, std::forward<Args>(args)...),
                void()) {
  allocator.construct(object, std::forward<Args>(args)...);
}
template <class A, class T, class... Args>
void __allocator_construct(long, A &, T *object, Args &&...args) {
  ::new (static_cast<void *>(object)) T(std::forward<Args>(args)...);
}
template <class A, class T, class... Args>
void allocator_traits_construct(A &allocator, T *object, Args &&...args) {
  __allocator_construct(0, allocator, object, std::forward<Args>(args)...);
}

template <class A, class T>
auto __allocator_destroy(int, A &allocator, T *object)
    -> decltype(allocator.destroy(object), void()) {
  allocator.destroy(object);
}
template <class A, class T> void __allocator_destroy(long, A &, T *object) {
  object->~T();
}
template <class A, class T>
void allocator_traits_destroy(A &allocator, T *object) {
  __allocator_destroy(0, allocator, object);
}
