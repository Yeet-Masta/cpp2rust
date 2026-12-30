// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::vector that have no translation rule; see
// rules/string/library.h.
#include <string>
#include <vector>

template <class T, class A>
typename std::vector<T, A>::reverse_iterator
vector_rbegin(std::vector<T, A> &self) {
  return typename std::vector<T, A>::reverse_iterator(self.end());
}
template <class T, class A>
typename std::vector<T, A>::const_reverse_iterator
vector_rbegin(const std::vector<T, A> &self) {
  return typename std::vector<T, A>::const_reverse_iterator(self.end());
}
template <class T, class A>
typename std::vector<T, A>::const_reverse_iterator
vector_crbegin(const std::vector<T, A> &self) {
  return typename std::vector<T, A>::const_reverse_iterator(self.end());
}
template <class T, class A>
typename std::vector<T, A>::reverse_iterator
vector_rend(std::vector<T, A> &self) {
  return typename std::vector<T, A>::reverse_iterator(self.begin());
}
template <class T, class A>
typename std::vector<T, A>::const_reverse_iterator
vector_rend(const std::vector<T, A> &self) {
  return typename std::vector<T, A>::const_reverse_iterator(self.begin());
}
template <class T, class A>
typename std::vector<T, A>::const_reverse_iterator
vector_crend(const std::vector<T, A> &self) {
  return typename std::vector<T, A>::const_reverse_iterator(self.begin());
}

template <class T, class A>
typename std::vector<T, A>::reference
throwing_vector_at(std::vector<T, A> &self, size_t n) {
  if (n >= self.size()) {
    std::__throw_out_of_range(
        ("vector::_M_range_check: __n (which is " + std::to_string(n) +
         ") >= this->size() (which is " + std::to_string(self.size()) + ")")
            .c_str());
  }
  return self[n];
}

template <class T, class A>
typename std::vector<T, A>::const_reference
throwing_vector_at(const std::vector<T, A> &self, size_t n) {
  if (n >= self.size()) {
    std::__throw_out_of_range(
        ("vector::_M_range_check: __n (which is " + std::to_string(n) +
         ") >= this->size() (which is " + std::to_string(self.size()) + ")")
            .c_str());
  }
  return self[n];
}

template <class T, class A>
void throwing_vector_reserve(std::vector<T, A> &self, size_t n) {
  if (n > self.max_size()) {
    std::__throw_length_error("vector::reserve");
  }
  self.reserve(n);
}
