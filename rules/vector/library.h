// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::vector that have no translation rule; see
// rules/string/library.h.
#include <algorithm>
#include <iterator>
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

#if __cplusplus >= 201703L
template <class A, class... Args>
typename std::vector<bool, A>::reference
vector_emplace_back(std::vector<bool, A> &self, Args &&...args) {
  self.push_back(bool(std::forward<Args>(args)...));
  return self.back();
}
#endif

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

template <class = void>
void _Bit_reference_std_swap(std::_Bit_reference a, std::_Bit_reference b) {
  bool old = a;
  a = static_cast<bool>(b);
  b = old;
}
template <class = void>
void _Bit_reference_std_swap(std::_Bit_reference a, bool &b) {
  bool old = a;
  a = b;
  b = old;
}
template <class = void>
void _Bit_reference_std_swap(bool &a, std::_Bit_reference b) {
  bool old = a;
  a = static_cast<bool>(b);
  b = old;
}
template <class = void>
void vector_swap(std::_Bit_reference a, std::_Bit_reference b) {
  bool old = a;
  a = static_cast<bool>(b);
  b = old;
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

// More than the address space holds can't be allocated.
template <class T> void check_memory_of_vector(size_t n) {
  if (n > (size_t(1) << 47) / sizeof(T)) {
    std::__throw_bad_alloc();
  }
}

template <class T, class A>
void throwing_vector_reserve(std::vector<T, A> &self, size_t n) {
  if (n > self.max_size()) {
    std::__throw_length_error("vector::reserve");
  }
  check_memory_of_vector<T>(n);
  self.reserve(n);
}

template <class T, class A>
std::vector<T, A> throwing_vector_construct(size_t n,
                                            const A &allocator = A()) {
  if (n > static_cast<size_t>(__PTRDIFF_MAX__) / sizeof(T)) {
    std::__throw_length_error(
        "cannot create std::vector larger than max_size()");
  }
  check_memory_of_vector<T>(n);
  return std::vector<T, A>(n, allocator);
}

template <class T, class A>
std::vector<T, A> throwing_vector_construct(size_t n, const T &value,
                                            const A &allocator = A()) {
  if (n > static_cast<size_t>(__PTRDIFF_MAX__) / sizeof(T)) {
    std::__throw_length_error(
        "cannot create std::vector larger than max_size()");
  }
  check_memory_of_vector<T>(n);
  return std::vector<T, A>(n, value, allocator);
}

template <class T, class A>
void throwing_vector_resize(std::vector<T, A> &self, size_t n) {
  if (n > self.max_size()) {
    std::__throw_length_error("vector::_M_default_append");
  }
  check_memory_of_vector<T>(n);
  self.resize(n);
}

template <class T, class A>
void throwing_vector_resize(std::vector<T, A> &self, size_t n, const T &value) {
  if (n > self.max_size()) {
    std::__throw_length_error("vector::_M_fill_insert");
  }
  check_memory_of_vector<T>(n);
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
  check_memory_of_vector<T>(self.size() + n);
  return self.insert(position, n, value);
}

#if __cplusplus >= 202002L
template <class T, class A, class Pred>
size_t vector_std_erase_if_generic(std::vector<T, A> &self, Pred pred) {
  return std::erase_if(self, [&pred](T &value) -> bool { return pred(value); });
}
#endif

// [sequence.reqmts]: a range of forward iterators needs one allocation.
template <class T, class A, class I>
void vector_reserve_range(std::vector<T, A> &, const I &, const I &,
                          std::input_iterator_tag) {}
template <class T, class A, class I>
void vector_reserve_range(std::vector<T, A> &self, const I &first,
                          const I &last, std::forward_iterator_tag) {
  self.reserve(std::distance(first, last));
}

// The iterators whose operator* returns an object.
template <class T, class A, class I>
std::vector<T, A> vector_construct_values(I first, I last,
                                          const A &allocator = A()) {
  std::vector<T, A> result(allocator);
  vector_reserve_range(result, first, last,
                       typename std::iterator_traits<I>::iterator_category());
  for (; first != last; ++first) {
    result.emplace_back(*first);
  }
  return result;
}
template <class T, class A, class I>
void vector_assign_values(std::vector<T, A> &self, I first, I last) {
  self.clear();
  vector_reserve_range(self, first, last,
                       typename std::iterator_traits<I>::iterator_category());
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

// [vector.bool.hash], of FNV-1a.
template <class A>
size_t hash_operator_Call(const std::hash<std::vector<bool, A>> &,
                          const std::vector<bool, A> &bits) noexcept {
  size_t hash = 14695981039346656037u;
  size_t byte = 0;
  for (size_t i = 0; i < bits.size(); ++i) {
    byte = byte * 2 + bits[i];
    if (i % 8 == 7) {
      hash = (hash ^ byte) * 1099511628211u;
      byte = 0;
    }
  }
  return ((hash ^ byte) * 1099511628211u ^ bits.size()) * 1099511628211u;
}
