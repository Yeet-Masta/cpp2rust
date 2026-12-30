// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::vector that have no translation rule; see
// rules/string/library.h.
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
