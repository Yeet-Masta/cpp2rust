// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of <iterator> that have no translation rule; see
// rules/algorithm/library.h.
#include <initializer_list>
#include <iterator>

template <class C> auto rbegin(C &c) -> decltype(c.rbegin()) {
  return c.rbegin();
}
template <class C> auto rbegin(const C &c) -> decltype(c.rbegin()) {
  return c.rbegin();
}
template <class T, size_t N> std::reverse_iterator<T *> rbegin(T (&array)[N]) {
  return std::reverse_iterator<T *>(array + N);
}
template <class T>
std::reverse_iterator<const T *> rbegin(std::initializer_list<T> list) {
  return std::reverse_iterator<const T *>(list.end());
}
#if __cplusplus >= 201402L
template <class C> auto crbegin(const C &c) -> decltype(std::rbegin(c)) {
  return std::rbegin(c);
}
#endif
template <class T> constexpr const T *begin(std::initializer_list<T> list) {
  return list.begin();
}
template <class T> constexpr const T *end(std::initializer_list<T> list) {
  return list.end();
}
template <class C> auto rend(C &c) -> decltype(c.rend()) { return c.rend(); }
template <class C> auto rend(const C &c) -> decltype(c.rend()) {
  return c.rend();
}
template <class T, size_t N> std::reverse_iterator<T *> rend(T (&array)[N]) {
  return std::reverse_iterator<T *>(array + 0);
}
template <class T>
std::reverse_iterator<const T *> rend(std::initializer_list<T> list) {
  return std::reverse_iterator<const T *>(list.begin());
}
#if __cplusplus >= 201402L
template <class C> auto crend(const C &c) -> decltype(std::rend(c)) {
  return std::rend(c);
}
#endif

#if __cplusplus >= 202002L
// [pointer.conversion].
template <class T> constexpr T *to_address(T *p) noexcept { return p; }

template <class Ptr> constexpr auto to_address(const Ptr &p) noexcept {
  if constexpr (requires { std::pointer_traits<Ptr>::to_address(p); }) {
    return std::pointer_traits<Ptr>::to_address(p);
  } else {
    return cpp2rust_library::to_address(p.operator->());
  }
}

// The name that libstdc++ uses for it.
template <class T> constexpr T *__to_address(T *p) noexcept { return p; }

template <class Ptr> constexpr auto __to_address(const Ptr &p) noexcept {
  return cpp2rust_library::to_address(p);
}

template <class T, class C>
std::strong_ordering __normal_iterator_operator_Spaceship(
    const __gnu_cxx::__normal_iterator<T, C> &a,
    const __gnu_cxx::__normal_iterator<T, C> &b) {
  return (a - b) <=> 0;
}
template <class T, class U, class C>
std::strong_ordering __normal_iterator_operator_Spaceship(
    const __gnu_cxx::__normal_iterator<T, C> &a,
    const __gnu_cxx::__normal_iterator<U, C> &b) {
  return (a - b) <=> 0;
}
template <class T, class C>
T *__normal_iterator_std___to_address(
    const __gnu_cxx::__normal_iterator<T *, C> &it) {
  return std::addressof(*it);
}
#else
template <class T, class U, class C>
bool __normal_iterator_operator_ExclaimEqual(
    const __gnu_cxx::__normal_iterator<T, C> &a,
    const __gnu_cxx::__normal_iterator<U, C> &b) {
  return !(a == b);
}
template <class T, class U, class C>
bool __normal_iterator_operator_Less(
    const __gnu_cxx::__normal_iterator<T, C> &a,
    const __gnu_cxx::__normal_iterator<U, C> &b) {
  return (a - b) < 0;
}
template <class T, class U, class C>
bool __normal_iterator_operator_Greater(
    const __gnu_cxx::__normal_iterator<T, C> &a,
    const __gnu_cxx::__normal_iterator<U, C> &b) {
  return (a - b) > 0;
}
template <class T, class U, class C>
bool __normal_iterator_operator_LessEqual(
    const __gnu_cxx::__normal_iterator<T, C> &a,
    const __gnu_cxx::__normal_iterator<U, C> &b) {
  return (a - b) <= 0;
}
template <class T, class U, class C>
bool __normal_iterator_operator_GreaterEqual(
    const __gnu_cxx::__normal_iterator<T, C> &a,
    const __gnu_cxx::__normal_iterator<U, C> &b) {
  return (a - b) >= 0;
}
#endif
// Of an iterator and a const one.
template <class T, class U, class C>
std::ptrdiff_t
__normal_iterator_operator_Minus(const __gnu_cxx::__normal_iterator<T, C> &a,
                                 const __gnu_cxx::__normal_iterator<U, C> &b) {
  typedef __gnu_cxx::__normal_iterator<
      typename std::add_pointer<typename std::add_const<
          typename std::remove_pointer<T>::type>::type>::type,
      C>
      Iterator;
  return Iterator(a) - Iterator(b);
}
