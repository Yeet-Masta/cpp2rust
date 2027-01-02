// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::array that have no translation rule; see
// rules/string/library.h.
#include <array>
#include <cstdlib>
#include <utility>

template <class T, size_t N>
typename std::array<T, N>::iterator array_begin(std::array<T, N> &self) {
  return self.data();
}
template <class T, size_t N>
typename std::array<T, N>::const_iterator
array_begin(const std::array<T, N> &self) {
  return self.data();
}
template <class T, size_t N>
typename std::array<T, N>::iterator array_end(std::array<T, N> &self) {
  return self.data() + N;
}
template <class T, size_t N>
typename std::array<T, N>::const_iterator
array_end(const std::array<T, N> &self) {
  return self.data() + N;
}
template <class T, size_t N>
typename std::array<T, N>::reverse_iterator
array_rbegin(std::array<T, N> &self) {
  return typename std::array<T, N>::reverse_iterator(self.end());
}
template <class T, size_t N>
typename std::array<T, N>::const_reverse_iterator
array_rbegin(const std::array<T, N> &self) {
  return typename std::array<T, N>::const_reverse_iterator(self.end());
}
template <class T, size_t N>
typename std::array<T, N>::const_reverse_iterator
array_crbegin(const std::array<T, N> &self) {
  return typename std::array<T, N>::const_reverse_iterator(self.end());
}
template <class T, size_t N>
typename std::array<T, N>::reverse_iterator array_rend(std::array<T, N> &self) {
  return typename std::array<T, N>::reverse_iterator(self.begin());
}
template <class T, size_t N>
typename std::array<T, N>::const_reverse_iterator
array_rend(const std::array<T, N> &self) {
  return typename std::array<T, N>::const_reverse_iterator(self.begin());
}
template <class T, size_t N>
typename std::array<T, N>::const_reverse_iterator
array_crend(const std::array<T, N> &self) {
  return typename std::array<T, N>::const_reverse_iterator(self.begin());
}
template <class T, size_t N>
typename std::array<T, N>::const_iterator
array_cbegin(const std::array<T, N> &self) {
  return self.begin();
}
template <class T, size_t N>
typename std::array<T, N>::const_iterator
array_cend(const std::array<T, N> &self) {
  return self.end();
}
template <class T, size_t N>
constexpr bool array_empty(const std::array<T, N> &) {
  return N == 0;
}
template <class T, size_t N>
constexpr size_t array_max_size(const std::array<T, N> &) {
  return N;
}
template <class T, size_t N> T &array_at(std::array<T, N> &self, size_t n) {
  if (n >= N) {
    std::__throw_out_of_range("array::at");
  }
  return self[n];
}
template <class T, size_t N>
const T &array_at(const std::array<T, N> &self, size_t n) {
  if (n >= N) {
    std::__throw_out_of_range("array::at");
  }
  return self[n];
}
template <class T, size_t N> T &array_front(std::array<T, N> &self) {
  return self[0];
}
template <class T, size_t N>
const T &array_front(const std::array<T, N> &self) {
  return self[0];
}
template <class T, size_t N> T &array_back(std::array<T, N> &self) {
  return self[N - 1];
}
template <class T, size_t N> const T &array_back(const std::array<T, N> &self) {
  return self[N - 1];
}
template <class T, size_t N>
void array_fill(std::array<T, N> &self, const T &value) {
  T copy = value;
  for (size_t i = 0; i < N; ++i) {
    self[i] = copy;
  }
}
template <class T, size_t N>
void array_swap(std::array<T, N> &self, std::array<T, N> &other) {
  for (size_t i = 0; i < N; ++i) {
    std::swap(self[i], other[i]);
  }
}

#if __cplusplus >= 202002L
// [array.creation]
template <class T, size_t N, size_t... Is>
std::array<typename std::remove_cv<T>::type, N>
array_of_elements(T (&elements)[N], std::index_sequence<Is...>) {
  return {{elements[Is]...}};
}
template <class T, size_t N, size_t... Is>
std::array<typename std::remove_cv<T>::type, N>
array_of_elements(T (&&elements)[N], std::index_sequence<Is...>) {
  return {{std::move(elements[Is])...}};
}
template <class T, size_t N>
std::array<typename std::remove_cv<T>::type, N> to_array(T (&elements)[N]) {
  return cpp2rust_library::array_of_elements(elements,
                                             std::make_index_sequence<N>());
}
template <class T, size_t N>
std::array<typename std::remove_cv<T>::type, N> to_array(T (&&elements)[N]) {
  return cpp2rust_library::array_of_elements(std::move(elements),
                                             std::make_index_sequence<N>());
}
#endif
