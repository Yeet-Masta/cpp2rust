// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::vector that have no translation rule; see
// rules/string/library.h.
#include <algorithm>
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

template <class A> void vector_flip(std::vector<bool, A> &self) {
  for (size_t i = 0; i < self.size(); ++i) {
    self[i] = !self[i];
  }
}

template <class = void>
bool _Bit_reference_operator_EqualEqual(const std::_Bit_reference &self,
                                        const std::_Bit_reference &other) {
  return static_cast<bool>(self) == static_cast<bool>(other);
}

template <class = void>
bool _Bit_reference_operator_Less(const std::_Bit_reference &self,
                                  const std::_Bit_reference &other) {
  return !static_cast<bool>(self) && static_cast<bool>(other);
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

template <class T, class A>
std::vector<T, A> throwing_vector_construct(size_t n,
                                            const A &allocator = A()) {
  if (n > static_cast<size_t>(__PTRDIFF_MAX__) / sizeof(T)) {
    std::__throw_length_error(
        "cannot create std::vector larger than max_size()");
  }
  return std::vector<T, A>(n, allocator);
}

template <class T, class A>
std::vector<T, A> throwing_vector_construct(size_t n, const T &value,
                                            const A &allocator = A()) {
  if (n > static_cast<size_t>(__PTRDIFF_MAX__) / sizeof(T)) {
    std::__throw_length_error(
        "cannot create std::vector larger than max_size()");
  }
  return std::vector<T, A>(n, value, allocator);
}

template <class T, class A>
void throwing_vector_resize(std::vector<T, A> &self, size_t n) {
  if (n > self.max_size()) {
    std::__throw_length_error("vector::_M_default_append");
  }
  self.resize(n);
}

template <class T, class A>
void throwing_vector_resize(std::vector<T, A> &self, size_t n, const T &value) {
  if (n > self.max_size()) {
    std::__throw_length_error("vector::_M_fill_insert");
  }
  self.resize(n, value);
}

template <class T, class A>
typename std::vector<T, A>::iterator
throwing_vector_insert(std::vector<T, A> &self,
                       typename std::vector<T, A>::const_iterator position,
                       size_t n, const T &value) {
  if (n > self.max_size() - self.size()) {
    std::__throw_length_error("vector::_M_fill_insert");
  }
  return self.insert(position, n, value);
}

#if __cplusplus >= 202002L
template <class T, class A, class Pred>
size_t vector_std_erase_if_generic(std::vector<T, A> &self, Pred pred) {
  return std::erase_if(self, [&pred](T &value) -> bool { return pred(value); });
}
#endif

// The iterators whose operator* returns an object.
template <class T, class A, class I>
std::vector<T, A> vector_construct_values(I first, I last,
                                          const A &allocator = A()) {
  std::vector<T, A> result(allocator);
  for (; first != last; ++first) {
    result.emplace_back(*first);
  }
  return result;
}
template <class T, class A, class I>
void vector_assign_values(std::vector<T, A> &self, I first, I last) {
  self.clear();
  for (; first != last; ++first) {
    self.emplace_back(*first);
  }
}
template <class T, class A, class I>
typename std::vector<T, A>::iterator
vector_insert_values(std::vector<T, A> &self,
                     typename std::vector<T, A>::const_iterator position,
                     I first, I last) {
  auto index = position - self.cbegin();
  auto size = static_cast<ptrdiff_t>(self.size());
  for (; first != last; ++first) {
    self.emplace_back(*first);
  }
  std::rotate(self.begin() + index, self.begin() + size, self.end());
  return self.begin() + index;
}
