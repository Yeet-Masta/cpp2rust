// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::basic_string that have no translation rule. A use of the
// member f is redirected to the basic_string_f below with the same parameters,
// after the object; see rules/algorithm/library.h.
//
// Those that take the characters of another string copy them first where they
// may be those of the string that is modified.
#include <algorithm>
#include <cerrno>
#include <cstdlib>
#include <initializer_list>
#include <string>
#if __cplusplus >= 201703L
#include <string_view>
#endif
#include <type_traits>
#include <utility>
#include <vector>

// [string.cons]. The template arguments of the string are explicit.
template <class C, class T, class A>
std::basic_string<C, T, A>
basic_string_construct(const std::basic_string<C, T, A> &other, size_t pos,
                       const A & = A()) {
  if (pos > other.size()) {
    std::__throw_out_of_range("basic_string::basic_string");
  }
  return std::basic_string<C, T, A>(other.data() + pos, other.size() - pos);
}
template <class C, class T, class A>
std::basic_string<C, T, A>
basic_string_construct(const std::basic_string<C, T, A> &other, size_t pos,
                       size_t n) {
  if (pos > other.size()) {
    std::__throw_out_of_range("basic_string::basic_string");
  }
  return std::basic_string<C, T, A>(other.data() + pos,
                                    std::min(n, other.size() - pos));
}
#if __cplusplus >= 201703L
// Of what converts to a string_view.
template <class C, class T, class A, class View>
std::enable_if_t<
    std::is_convertible_v<const View &, std::basic_string_view<C, T>>,
    std::basic_string<C, T, A>>
basic_string_construct(const View &view, size_t pos, size_t n,
                       const A & = A()) {
  const std::basic_string_view<C, T> chars = view;
  if (pos > chars.size()) {
    std::__throw_out_of_range("basic_string::basic_string");
  }
  return std::basic_string<C, T, A>(chars.data() + pos,
                                    std::min(n, chars.size() - pos));
}
#endif
template <class C, class T, class A, class It>
std::basic_string<C, T, A> basic_string_construct(It first, It last,
                                                  const A & = A()) {
  std::basic_string<C, T, A> string;
  for (; first != last; ++first) {
    string.push_back(*first);
  }
  return string;
}
template <class C, class T, class A>
std::basic_string<C, T, A> basic_string_construct(std::initializer_list<C> list,
                                                  const A & = A()) {
  return std::basic_string<C, T, A>(list.begin(), list.size());
}

template <class C, class T, class A>
std::basic_string<C, T, A>
basic_string_construct(const std::basic_string<C, T, A> &other, size_t pos,
                       size_t n, const A &) {
  return std::basic_string<C, T, A>(other, pos, n);
}
template <class C, class T, class A>
std::basic_string<C, T, A> basic_string_construct(const C *chars, const A &) {
  return std::basic_string<C, T, A>(chars);
}
template <class C, class T, class A>
std::basic_string<C, T, A> basic_string_construct(const C *chars, size_t n,
                                                  const A &) {
  return std::basic_string<C, T, A>(chars, n);
}
template <class C, class T, class A>
std::basic_string<C, T, A> basic_string_construct(size_t n, C c, const A &) {
  return std::basic_string<C, T, A>(n, c);
}

// [string.capacity]
template <class C, class T, class A>
size_t basic_string_max_size(const std::basic_string<C, T, A> &) {
  return static_cast<size_t>(-1) / 2 / sizeof(C) - 1;
}
template <class C, class T, class A, class Operation>
void basic_string_resize_and_overwrite(std::basic_string<C, T, A> &self,
                                       size_t n, Operation operation) {
  self.resize(n);
  try {
    n = static_cast<size_t>(std::move(operation)(self.data(), +n));
  } catch (...) {
    self.clear();
    throw;
  }
  self.resize(n);
}
template <class C, class T, class A>
void basic_string_resize(std::basic_string<C, T, A> &self, size_t n, C c) {
  if (n > self.size()) {
    self.append(n - self.size(), c);
  } else {
    self.resize(n);
  }
}

// [string.iterators]
template <class C, class T, class A>
typename std::basic_string<C, T, A>::reverse_iterator
basic_string_rbegin(std::basic_string<C, T, A> &self) {
  return typename std::basic_string<C, T, A>::reverse_iterator(self.end());
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::const_reverse_iterator
basic_string_rbegin(const std::basic_string<C, T, A> &self) {
  return
      typename std::basic_string<C, T, A>::const_reverse_iterator(self.end());
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::const_reverse_iterator
basic_string_crbegin(const std::basic_string<C, T, A> &self) {
  return
      typename std::basic_string<C, T, A>::const_reverse_iterator(self.end());
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::reverse_iterator
basic_string_rend(std::basic_string<C, T, A> &self) {
  return typename std::basic_string<C, T, A>::reverse_iterator(self.begin());
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::const_reverse_iterator
basic_string_rend(const std::basic_string<C, T, A> &self) {
  return
      typename std::basic_string<C, T, A>::const_reverse_iterator(self.begin());
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::const_reverse_iterator
basic_string_crend(const std::basic_string<C, T, A> &self) {
  return
      typename std::basic_string<C, T, A>::const_reverse_iterator(self.begin());
}

// [string.access]
template <class C, class T, class A>
const C &basic_string_at(const std::basic_string<C, T, A> &self, size_t pos) {
  if (pos >= self.size()) {
    std::__throw_out_of_range("basic_string::at");
  }
  return self[pos];
}

// [string.append]
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_append(std::basic_string<C, T, A> &self,
                    const std::basic_string<C, T, A> &other, size_t pos,
                    size_t n = std::basic_string<C, T, A>::npos) {
  return self.append(std::basic_string<C, T, A>(other, pos, n));
}
template <class C, class T, class A, class It>
std::basic_string<C, T, A> &
basic_string_append(std::basic_string<C, T, A> &self, It first, It last) {
  return self.append(std::basic_string<C, T, A>(first, last));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_append(std::basic_string<C, T, A> &self,
                    std::initializer_list<C> list) {
  return self.append(list.begin(), list.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_operator_PlusEqual(std::basic_string<C, T, A> &self,
                                std::initializer_list<C> list) {
  return self.append(list.begin(), list.size());
}

// [string.assign]
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self,
                    const std::basic_string<C, T, A> &other) {
  return self = other;
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self,
                    std::basic_string<C, T, A> &&other) {
  return self = std::move(other);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self,
                    const std::basic_string<C, T, A> &other, size_t pos,
                    size_t n = std::basic_string<C, T, A>::npos) {
  return self = std::basic_string<C, T, A>(other, pos, n);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self, const C *chars,
                    size_t n) {
  return self = std::basic_string<C, T, A>(chars, n);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self, const C *chars) {
  return self = std::basic_string<C, T, A>(chars);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self, size_t n, C c) {
  self.clear();
  return self.append(n, c);
}
template <class C, class T, class A, class It>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self, It first, It last) {
  return self = std::basic_string<C, T, A>(first, last);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self,
                    std::initializer_list<C> list) {
  self.clear();
  return self.append(list.begin(), list.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_operator_Equal(std::basic_string<C, T, A> &self,
                            std::initializer_list<C> list) {
  self.clear();
  return self.append(list.begin(), list.size());
}

// [string.insert]
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                    const C *chars, size_t n) {
  return self.insert(pos, std::basic_string<C, T, A>(chars, n));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                    const std::basic_string<C, T, A> &other, size_t from,
                    size_t n = std::basic_string<C, T, A>::npos) {
  return self.insert(pos, std::basic_string<C, T, A>(other, from, n));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_insert(std::basic_string<C, T, A> &self, size_t pos, size_t n,
                    C c) {
  return self.insert(pos, std::basic_string<C, T, A>(n, c));
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::iterator basic_string_insert(
    std::basic_string<C, T, A> &self,
    typename std::basic_string<C, T, A>::const_iterator position, C c) {
  size_t pos = position - self.cbegin();
  self.insert(pos, std::basic_string<C, T, A>(1, c));
  return self.begin() + pos;
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::iterator basic_string_insert(
    std::basic_string<C, T, A> &self,
    typename std::basic_string<C, T, A>::const_iterator position, size_t n,
    C c) {
  size_t pos = position - self.cbegin();
  self.insert(pos, std::basic_string<C, T, A>(n, c));
  return self.begin() + pos;
}
template <class C, class T, class A, class It>
typename std::basic_string<C, T, A>::iterator basic_string_insert(
    std::basic_string<C, T, A> &self,
    typename std::basic_string<C, T, A>::const_iterator position, It first,
    It last) {
  size_t pos = position - self.cbegin();
  self.insert(pos, std::basic_string<C, T, A>(first, last));
  return self.begin() + pos;
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::iterator basic_string_insert(
    std::basic_string<C, T, A> &self,
    typename std::basic_string<C, T, A>::const_iterator position,
    std::initializer_list<C> list) {
  size_t pos = position - self.cbegin();
  self.insert(pos, std::basic_string<C, T, A>(list.begin(), list.size()));
  return self.begin() + pos;
}

// [string.erase]
template <class C, class T, class A>
typename std::basic_string<C, T, A>::iterator basic_string_erase(
    std::basic_string<C, T, A> &self,
    typename std::basic_string<C, T, A>::const_iterator position) {
  size_t pos = position - self.cbegin();
  self.erase(pos, 1);
  return self.begin() + pos;
}
template <class C, class T, class A>
typename std::basic_string<C, T, A>::iterator
basic_string_erase(std::basic_string<C, T, A> &self,
                   typename std::basic_string<C, T, A>::const_iterator first,
                   typename std::basic_string<C, T, A>::const_iterator last) {
  size_t pos = first - self.cbegin();
  self.erase(pos, last - first);
  return self.begin() + pos;
}
template <class C, class T, class A, class U>
size_t basic_string_std_erase(std::basic_string<C, T, A> &self,
                              const U &value) {
  size_t kept = 0;
  for (size_t i = 0; i < self.size(); ++i) {
    if (!(self[i] == value)) {
      self[kept] = self[i];
      ++kept;
    }
  }
  size_t erased = self.size() - kept;
  self.resize(kept);
  return erased;
}
template <class C, class T, class A, class Predicate>
size_t basic_string_std_erase_if(std::basic_string<C, T, A> &self,
                                 Predicate predicate) {
  size_t kept = 0;
  for (size_t i = 0; i < self.size(); ++i) {
    if (!predicate(self[i])) {
      self[kept] = self[i];
      ++kept;
    }
  }
  size_t erased = self.size() - kept;
  self.resize(kept);
  return erased;
}

// [string.replace]
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self, size_t pos, size_t count,
                     const std::basic_string<C, T, A> &other) {
  if (&other == &self) {
    std::basic_string<C, T, A> copy = other;
    return self.replace(pos, count, copy.data(), copy.size());
  }
  return self.replace(pos, count, other.data(), other.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self, size_t pos, size_t count,
                     const std::basic_string<C, T, A> &other, size_t from,
                     size_t n = std::basic_string<C, T, A>::npos) {
  std::basic_string<C, T, A> copy(other, from, n);
  return self.replace(pos, count, copy.data(), copy.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self, size_t pos, size_t count,
                     const C *chars) {
  std::basic_string<C, T, A> copy(chars);
  return self.replace(pos, count, copy.data(), copy.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self, size_t pos, size_t count,
                     size_t n, C c) {
  std::basic_string<C, T, A> chars(n, c);
  return self.replace(pos, count, chars.data(), chars.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self,
                     typename std::basic_string<C, T, A>::const_iterator first,
                     typename std::basic_string<C, T, A>::const_iterator last,
                     const std::basic_string<C, T, A> &other) {
  std::basic_string<C, T, A> copy = other;
  return self.replace(first - self.cbegin(), last - first, copy.data(),
                      copy.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self,
                     typename std::basic_string<C, T, A>::const_iterator first,
                     typename std::basic_string<C, T, A>::const_iterator last,
                     const C *chars, size_t n) {
  std::basic_string<C, T, A> copy(chars, n);
  return self.replace(first - self.cbegin(), last - first, copy.data(),
                      copy.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self,
                     typename std::basic_string<C, T, A>::const_iterator first,
                     typename std::basic_string<C, T, A>::const_iterator last,
                     const C *chars) {
  std::basic_string<C, T, A> copy(chars);
  return self.replace(first - self.cbegin(), last - first, copy.data(),
                      copy.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self,
                     typename std::basic_string<C, T, A>::const_iterator first,
                     typename std::basic_string<C, T, A>::const_iterator last,
                     size_t n, C c) {
  std::basic_string<C, T, A> chars(n, c);
  return self.replace(first - self.cbegin(), last - first, chars.data(),
                      chars.size());
}
template <class C, class T, class A, class It>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self,
                     typename std::basic_string<C, T, A>::const_iterator first,
                     typename std::basic_string<C, T, A>::const_iterator last,
                     It from, It to) {
  std::basic_string<C, T, A> copy(from, to);
  return self.replace(first - self.cbegin(), last - first, copy.data(),
                      copy.size());
}

template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self,
                     typename std::basic_string<C, T, A>::const_iterator first,
                     typename std::basic_string<C, T, A>::const_iterator last,
                     std::initializer_list<C> list) {
  return self.replace(first - self.cbegin(), last - first, list.begin(),
                      list.size());
}

// [string.copy], [string.swap]
template <class C, class T, class A>
size_t basic_string_copy(const std::basic_string<C, T, A> &self, C *to,
                         size_t n, size_t pos = 0) {
  if (pos > self.size()) {
    std::__throw_out_of_range("basic_string::copy");
  }
  n = std::min(n, self.size() - pos);
  for (size_t i = 0; i < n; ++i) {
    to[i] = self[pos + i];
  }
  return n;
}
template <class C, class T, class A>
void basic_string_swap(std::basic_string<C, T, A> &self,
                       std::basic_string<C, T, A> &other) {
  std::swap(self, other);
}

// [string.compare]
template <class C, class T, class A>
int basic_string_compare(const std::basic_string<C, T, A> &self, size_t pos,
                         size_t count,
                         const std::basic_string<C, T, A> &other) {
  return self.substr(pos, count).compare(other);
}
template <class C, class T, class A>
int basic_string_compare(const std::basic_string<C, T, A> &self, size_t pos,
                         size_t count, const std::basic_string<C, T, A> &other,
                         size_t from,
                         size_t n = std::basic_string<C, T, A>::npos) {
  return self.substr(pos, count).compare(other.substr(from, n));
}
template <class C, class T, class A>
int basic_string_compare(const std::basic_string<C, T, A> &self, size_t pos,
                         size_t count, const C *chars) {
  return self.substr(pos, count).compare(chars);
}
template <class C, class T, class A>
int basic_string_compare(const std::basic_string<C, T, A> &self, size_t pos,
                         size_t count, const C *chars, size_t n) {
  return self.substr(pos, count).compare(std::basic_string<C, T, A>(chars, n));
}

// [string.starts.with], [string.ends.with], [string.contains]
template <class C, class T, class A>
bool basic_string_starts_with(const std::basic_string<C, T, A> &self, C c) {
  return !self.empty() && self[0] == c;
}
template <class C, class T, class A>
bool basic_string_starts_with(const std::basic_string<C, T, A> &self,
                              const C *chars) {
  size_t i = 0;
  while (chars[i] != C()) {
    if (i == self.size() || self[i] != chars[i]) {
      return false;
    }
    ++i;
  }
  return true;
}
template <class C, class T, class A>
bool basic_string_ends_with(const std::basic_string<C, T, A> &self, C c) {
  return !self.empty() && self[self.size() - 1] == c;
}
template <class C, class T, class A>
bool basic_string_ends_with(const std::basic_string<C, T, A> &self,
                            const C *chars) {
  std::basic_string<C, T, A> end(chars);
  return end.size() <= self.size() &&
         self.substr(self.size() - end.size()) == end;
}
template <class C, class T, class A>
bool basic_string_contains(const std::basic_string<C, T, A> &self, C c) {
  return self.find(c) != std::basic_string<C, T, A>::npos;
}
template <class C, class T, class A>
bool basic_string_contains(const std::basic_string<C, T, A> &self,
                           const C *chars) {
  return self.find(chars) != std::basic_string<C, T, A>::npos;
}

// [string.find]
template <class C> bool has_char(const C *chars, size_t n, C c) {
  for (size_t i = 0; i < n; ++i) {
    if (chars[i] == c) {
      return true;
    }
  }
  return false;
}
template <class C> size_t count_chars(const C *chars) {
  size_t n = 0;
  while (chars[n] != C()) {
    ++n;
  }
  return n;
}
template <class C, class T, class A>
size_t basic_string_find(const std::basic_string<C, T, A> &self, const C *chars,
                         size_t pos, size_t n) {
  return self.find(std::basic_string<C, T, A>(chars, n), pos);
}
template <class C, class T, class A>
size_t basic_string_rfind(const std::basic_string<C, T, A> &self,
                          const C *chars, size_t pos, size_t n) {
  return self.rfind(std::basic_string<C, T, A>(chars, n), pos);
}
template <class C, class T, class A>
size_t basic_string_find_first_of(const std::basic_string<C, T, A> &self,
                                  const C *chars, size_t pos, size_t n) {
  for (size_t i = pos; i < self.size(); ++i) {
    if (cpp2rust_library::has_char(chars, n, self[i])) {
      return i;
    }
  }
  return std::basic_string<C, T, A>::npos;
}
template <class C, class T, class A>
size_t basic_string_find_first_of(const std::basic_string<C, T, A> &self,
                                  const C *chars, size_t pos = 0) {
  return self.find_first_of(chars, pos, cpp2rust_library::count_chars(chars));
}
template <class C, class T, class A>
size_t basic_string_find_first_of(const std::basic_string<C, T, A> &self,
                                  const std::basic_string<C, T, A> &chars,
                                  size_t pos = 0) {
  return self.find_first_of(chars.data(), pos, chars.size());
}
template <class C, class T, class A>
size_t basic_string_find_first_of(const std::basic_string<C, T, A> &self, C c,
                                  size_t pos = 0) {
  return self.find_first_of(&c, pos, 1);
}
template <class C, class T, class A>
size_t basic_string_find_first_not_of(const std::basic_string<C, T, A> &self,
                                      const C *chars, size_t pos, size_t n) {
  for (size_t i = pos; i < self.size(); ++i) {
    if (!cpp2rust_library::has_char(chars, n, self[i])) {
      return i;
    }
  }
  return std::basic_string<C, T, A>::npos;
}
template <class C, class T, class A>
size_t basic_string_find_first_not_of(const std::basic_string<C, T, A> &self,
                                      const C *chars, size_t pos = 0) {
  return self.find_first_not_of(chars, pos,
                                cpp2rust_library::count_chars(chars));
}
template <class C, class T, class A>
size_t basic_string_find_first_not_of(const std::basic_string<C, T, A> &self,
                                      const std::basic_string<C, T, A> &chars,
                                      size_t pos = 0) {
  return self.find_first_not_of(chars.data(), pos, chars.size());
}
template <class C, class T, class A>
size_t basic_string_find_first_not_of(const std::basic_string<C, T, A> &self,
                                      C c, size_t pos = 0) {
  return self.find_first_not_of(&c, pos, 1);
}
template <class C, class T, class A>
size_t basic_string_find_last_of(const std::basic_string<C, T, A> &self,
                                 const C *chars, size_t pos, size_t n) {
  if (self.empty()) {
    return std::basic_string<C, T, A>::npos;
  }
  for (size_t i = std::min(pos, self.size() - 1) + 1; i > 0; --i) {
    if (cpp2rust_library::has_char(chars, n, self[i - 1])) {
      return i - 1;
    }
  }
  return std::basic_string<C, T, A>::npos;
}
template <class C, class T, class A>
size_t
basic_string_find_last_of(const std::basic_string<C, T, A> &self,
                          const C *chars,
                          size_t pos = std::basic_string<C, T, A>::npos) {
  return self.find_last_of(chars, pos, cpp2rust_library::count_chars(chars));
}
template <class C, class T, class A>
size_t
basic_string_find_last_of(const std::basic_string<C, T, A> &self,
                          const std::basic_string<C, T, A> &chars,
                          size_t pos = std::basic_string<C, T, A>::npos) {
  return self.find_last_of(chars.data(), pos, chars.size());
}
template <class C, class T, class A>
size_t
basic_string_find_last_of(const std::basic_string<C, T, A> &self, C c,
                          size_t pos = std::basic_string<C, T, A>::npos) {
  return self.find_last_of(&c, pos, 1);
}
template <class C, class T, class A>
size_t basic_string_find_last_not_of(const std::basic_string<C, T, A> &self,
                                     const C *chars, size_t pos, size_t n) {
  if (self.empty()) {
    return std::basic_string<C, T, A>::npos;
  }
  for (size_t i = std::min(pos, self.size() - 1) + 1; i > 0; --i) {
    if (!cpp2rust_library::has_char(chars, n, self[i - 1])) {
      return i - 1;
    }
  }
  return std::basic_string<C, T, A>::npos;
}
template <class C, class T, class A>
size_t
basic_string_find_last_not_of(const std::basic_string<C, T, A> &self,
                              const C *chars,
                              size_t pos = std::basic_string<C, T, A>::npos) {
  return self.find_last_not_of(chars, pos,
                               cpp2rust_library::count_chars(chars));
}
template <class C, class T, class A>
size_t
basic_string_find_last_not_of(const std::basic_string<C, T, A> &self,
                              const std::basic_string<C, T, A> &chars,
                              size_t pos = std::basic_string<C, T, A>::npos) {
  return self.find_last_not_of(chars.data(), pos, chars.size());
}
template <class C, class T, class A>
size_t
basic_string_find_last_not_of(const std::basic_string<C, T, A> &self, C c,
                              size_t pos = std::basic_string<C, T, A>::npos) {
  return self.find_last_not_of(&c, pos, 1);
}

// [string.conversions]
template <class = void>
double stod(const std::string &string, size_t *end = nullptr) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  double value = strtod(begin, &after);
  if (after == begin) {
    std::__throw_invalid_argument("stod");
  }
  if (errno == ERANGE) {
    std::__throw_out_of_range("stod");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
long double stold(const std::string &string, size_t *end = nullptr) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  long double value = strtold(begin, &after);
  if (after == begin) {
    std::__throw_invalid_argument("stold");
  }
  if (errno == ERANGE) {
    std::__throw_out_of_range("stold");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
float stof(const std::string &string, size_t *end = nullptr) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  float value = strtof(begin, &after);
  if (after == begin) {
    std::__throw_invalid_argument("stof");
  }
  if (errno == ERANGE) {
    std::__throw_out_of_range("stof");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
long stol(const std::string &string, size_t *end = nullptr, int base = 10) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  long value = strtol(begin, &after, base);
  if (after == begin) {
    std::__throw_invalid_argument("stol");
  }
  if (errno == ERANGE) {
    std::__throw_out_of_range("stol");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
long long stoll(const std::string &string, size_t *end = nullptr,
                int base = 10) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  long long value = strtoll(begin, &after, base);
  if (after == begin) {
    std::__throw_invalid_argument("stoll");
  }
  if (errno == ERANGE) {
    std::__throw_out_of_range("stoll");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
unsigned long stoul(const std::string &string, size_t *end = nullptr,
                    int base = 10) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  unsigned long value = strtoul(begin, &after, base);
  if (after == begin) {
    std::__throw_invalid_argument("stoul");
  }
  if (errno == ERANGE) {
    std::__throw_out_of_range("stoul");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
unsigned long long stoull(const std::string &string, size_t *end = nullptr,
                          int base = 10) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  unsigned long long value = strtoull(begin, &after, base);
  if (after == begin) {
    std::__throw_invalid_argument("stoull");
  }
  if (errno == ERANGE) {
    std::__throw_out_of_range("stoull");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
int stoi(const std::string &string, size_t *end = nullptr, int base = 10) {
  const char *begin = string.c_str();
  char *after = nullptr;
  int saved = errno;
  errno = 0;
  long value = strtol(begin, &after, base);
  if (after == begin) {
    std::__throw_invalid_argument("stoi");
  }
  if (errno == ERANGE || value != static_cast<int>(value)) {
    std::__throw_out_of_range("stoi");
  }
  errno = saved;
  if (end != nullptr) {
    *end = after - begin;
  }
  return static_cast<int>(value);
}

// The functions for std::wstring call those for std::string.
template <class = void> std::string narrow_number(const std::wstring &string) {
  std::string chars;
  for (wchar_t c : string) {
    chars.push_back(c > 0 && c < 128 ? static_cast<char>(c) : '?');
  }
  return chars;
}
template <class = void> std::wstring widen_number(const std::string &string) {
  std::wstring chars;
  for (char c : string) {
    chars.push_back(static_cast<wchar_t>(c));
  }
  return chars;
}
template <class = void>
double stod(const std::wstring &string, size_t *end = nullptr) {
  return std::stod(cpp2rust_library::narrow_number(string), end);
}
template <class = void>
float stof(const std::wstring &string, size_t *end = nullptr) {
  return std::stof(cpp2rust_library::narrow_number(string), end);
}
template <class = void>
long double stold(const std::wstring &string, size_t *end = nullptr) {
  return std::stold(cpp2rust_library::narrow_number(string), end);
}
template <class = void>
int stoi(const std::wstring &string, size_t *end = nullptr, int base = 10) {
  return std::stoi(cpp2rust_library::narrow_number(string), end, base);
}
template <class = void>
long stol(const std::wstring &string, size_t *end = nullptr, int base = 10) {
  return std::stol(cpp2rust_library::narrow_number(string), end, base);
}
template <class = void>
long long stoll(const std::wstring &string, size_t *end = nullptr,
                int base = 10) {
  return std::stoll(cpp2rust_library::narrow_number(string), end, base);
}
template <class = void>
unsigned long stoul(const std::wstring &string, size_t *end = nullptr,
                    int base = 10) {
  return std::stoul(cpp2rust_library::narrow_number(string), end, base);
}
template <class = void>
unsigned long long stoull(const std::wstring &string, size_t *end = nullptr,
                          int base = 10) {
  return std::stoull(cpp2rust_library::narrow_number(string), end, base);
}
template <class = void> std::string to_string(long double value) {
  return std::to_string(static_cast<double>(value));
}
template <class = void> std::wstring to_wstring(int value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(unsigned value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(long value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(unsigned long value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(long long value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(unsigned long long value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(float value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(double value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}
template <class = void> std::wstring to_wstring(long double value) {
  return cpp2rust_library::widen_number(std::to_string(value));
}

// [string.cmp], with an array of characters.
template <class C, class T, class A>
bool basic_string_operator_Less(const std::basic_string<C, T, A> &a,
                                const C *b) {
  return a.compare(b) < 0;
}
template <class C, class T, class A>
bool basic_string_operator_Less(const C *a,
                                const std::basic_string<C, T, A> &b) {
  return 0 < b.compare(a);
}
template <class C, class T, class A>
bool basic_string_operator_Greater(const std::basic_string<C, T, A> &a,
                                   const C *b) {
  return a.compare(b) > 0;
}
template <class C, class T, class A>
bool basic_string_operator_Greater(const C *a,
                                   const std::basic_string<C, T, A> &b) {
  return 0 > b.compare(a);
}
template <class C, class T, class A>
bool basic_string_operator_LessEqual(const std::basic_string<C, T, A> &a,
                                     const C *b) {
  return a.compare(b) <= 0;
}
template <class C, class T, class A>
bool basic_string_operator_LessEqual(const C *a,
                                     const std::basic_string<C, T, A> &b) {
  return 0 <= b.compare(a);
}
template <class C, class T, class A>
bool basic_string_operator_GreaterEqual(const std::basic_string<C, T, A> &a,
                                        const C *b) {
  return a.compare(b) >= 0;
}
template <class C, class T, class A>
bool basic_string_operator_GreaterEqual(const C *a,
                                        const std::basic_string<C, T, A> &b) {
  return 0 >= b.compare(a);
}
template <class C, class T, class A>
bool basic_string_operator_EqualEqual(const std::basic_string<C, T, A> &a,
                                      const C *b) {
  return a.compare(b) == 0;
}
template <class C, class T, class A>
bool basic_string_operator_EqualEqual(const C *a,
                                      const std::basic_string<C, T, A> &b) {
  return 0 == b.compare(a);
}
template <class C, class T, class A>
bool basic_string_operator_ExclaimEqual(const std::basic_string<C, T, A> &a,
                                        const C *b) {
  return a.compare(b) != 0;
}
template <class C, class T, class A>
bool basic_string_operator_ExclaimEqual(const C *a,
                                        const std::basic_string<C, T, A> &b) {
  return 0 != b.compare(a);
}

// [basic.string.literals]
template <class = void> std::string literal_s(const char *chars, size_t n) {
  return std::string(chars, n);
}
template <class = void> std::wstring literal_s(const wchar_t *chars, size_t n) {
  return std::wstring(chars, n);
}
template <class = void>
std::u16string literal_s(const char16_t *chars, size_t n) {
  return std::u16string(chars, n);
}
template <class = void>
std::u32string literal_s(const char32_t *chars, size_t n) {
  return std::u32string(chars, n);
}
#ifdef _GLIBCXX_USE_CHAR8_T
template <class = void>
std::u8string literal_s(const char8_t *chars, size_t n) {
  return std::u8string(chars, n);
}
#endif

#if __cplusplus >= 201703L
// The members that take a std::basic_string_view.
template <class C, class T, class A>
std::basic_string_view<C, T>
basic_string_convert(const std::basic_string<C, T, A> &self) {
  return std::basic_string_view<C, T>(self.data(), self.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A>
basic_string_construct(const std::basic_string_view<C, T> &view,
                       const A & = A()) {
  return std::basic_string<C, T, A>(view.data(), view.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A>
basic_string_construct(const std::basic_string_view<C, T> &view, size_t pos,
                       size_t n, const A & = A()) {
  return std::basic_string<C, T, A>(view.substr(pos, n));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_operator_PlusEqual(std::basic_string<C, T, A> &self,
                                const std::basic_string_view<C, T> &view) {
  return self.append(view.data(), view.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_append(std::basic_string<C, T, A> &self,
                    const std::basic_string_view<C, T> &view) {
  return self.append(view.data(), view.size());
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_append(std::basic_string<C, T, A> &self,
                    const std::basic_string_view<C, T> &view, size_t pos,
                    size_t n = std::basic_string<C, T, A>::npos) {
  return self.append(view.substr(pos, n));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_operator_Equal(std::basic_string<C, T, A> &self,
                            const std::basic_string_view<C, T> &view) {
  return self = std::basic_string<C, T, A>(view);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self,
                    const std::basic_string_view<C, T> &view) {
  return self = std::basic_string<C, T, A>(view);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_assign(std::basic_string<C, T, A> &self,
                    const std::basic_string_view<C, T> &view, size_t pos,
                    size_t n = std::basic_string<C, T, A>::npos) {
  return self = std::basic_string<C, T, A>(view.substr(pos, n));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                    const std::basic_string_view<C, T> &view) {
  return self.insert(pos, std::basic_string<C, T, A>(view));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                    const std::basic_string_view<C, T> &view, size_t from,
                    size_t n = std::basic_string<C, T, A>::npos) {
  return self.insert(pos, std::basic_string<C, T, A>(view.substr(from, n)));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self, size_t pos, size_t n,
                     const std::basic_string_view<C, T> &view) {
  return self.replace(pos, n, std::basic_string<C, T, A>(view));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self, size_t pos, size_t count,
                     const std::basic_string_view<C, T> &view, size_t from,
                     size_t n = std::basic_string<C, T, A>::npos) {
  return self.replace(pos, count,
                      std::basic_string<C, T, A>(view.substr(from, n)));
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
basic_string_replace(std::basic_string<C, T, A> &self,
                     typename std::basic_string<C, T, A>::const_iterator first,
                     typename std::basic_string<C, T, A>::const_iterator last,
                     const std::basic_string_view<C, T> &view) {
  return self.replace(first - self.cbegin(), last - first,
                      std::basic_string<C, T, A>(view));
}
template <class C, class T, class A>
size_t basic_string_find(const std::basic_string<C, T, A> &self,
                         const std::basic_string_view<C, T> &view,
                         size_t pos = 0) {
  return std::basic_string_view<C, T>(self).find(view, pos);
}
template <class C, class T, class A>
size_t basic_string_rfind(const std::basic_string<C, T, A> &self,
                          const std::basic_string_view<C, T> &view,
                          size_t pos = std::basic_string<C, T, A>::npos) {
  return std::basic_string_view<C, T>(self).rfind(view, pos);
}
template <class C, class T, class A>
size_t basic_string_find_first_of(const std::basic_string<C, T, A> &self,
                                  const std::basic_string_view<C, T> &view,
                                  size_t pos = 0) {
  return std::basic_string_view<C, T>(self).find_first_of(view, pos);
}
template <class C, class T, class A>
size_t basic_string_find_first_not_of(const std::basic_string<C, T, A> &self,
                                      const std::basic_string_view<C, T> &view,
                                      size_t pos = 0) {
  return std::basic_string_view<C, T>(self).find_first_not_of(view, pos);
}
template <class C, class T, class A>
size_t
basic_string_find_last_of(const std::basic_string<C, T, A> &self,
                          const std::basic_string_view<C, T> &view,
                          size_t pos = std::basic_string<C, T, A>::npos) {
  return std::basic_string_view<C, T>(self).find_last_of(view, pos);
}
template <class C, class T, class A>
size_t
basic_string_find_last_not_of(const std::basic_string<C, T, A> &self,
                              const std::basic_string_view<C, T> &view,
                              size_t pos = std::basic_string<C, T, A>::npos) {
  return std::basic_string_view<C, T>(self).find_last_not_of(view, pos);
}
template <class C, class T, class A>
int basic_string_compare(const std::basic_string<C, T, A> &self,
                         const std::basic_string_view<C, T> &view) {
  return std::basic_string_view<C, T>(self).compare(view);
}
template <class C, class T, class A>
int basic_string_compare(const std::basic_string<C, T, A> &self, size_t pos,
                         size_t n, const std::basic_string_view<C, T> &view) {
  return std::basic_string_view<C, T>(self).compare(pos, n, view);
}
template <class C, class T, class A>
bool basic_string_starts_with(const std::basic_string<C, T, A> &self,
                              std::basic_string_view<C, T> view) {
  return std::basic_string_view<C, T>(self).starts_with(view);
}
template <class C, class T, class A>
bool basic_string_ends_with(const std::basic_string<C, T, A> &self,
                            std::basic_string_view<C, T> view) {
  return std::basic_string_view<C, T>(self).ends_with(view);
}
template <class C, class T, class A>
bool basic_string_contains(const std::basic_string<C, T, A> &self,
                           std::basic_string_view<C, T> view) {
  return std::basic_string_view<C, T>(self).contains(view);
}
#endif

template <class C, class T, class A>
A basic_string_get_allocator(const std::basic_string<C, T, A> &) {
  return A();
}

// [char.traits.specializations]
template <class C> bool char_traits_eq(const C &a, const C &b) {
  return a == b;
}
template <class C> bool char_traits_lt(const C &a, const C &b) {
  if constexpr (std::is_same<C, char>::value) {
    return static_cast<unsigned char>(a) < static_cast<unsigned char>(b);
  } else {
    return a < b;
  }
}
template <class C> size_t char_traits_length(const C *chars) {
  size_t n = 0;
  while (chars[n] != C()) {
    ++n;
  }
  return n;
}
template <class C> int char_traits_compare(const C *a, const C *b, size_t n) {
  for (size_t i = 0; i < n; ++i) {
    if (std::char_traits<C>::lt(a[i], b[i])) {
      return -1;
    }
    if (std::char_traits<C>::lt(b[i], a[i])) {
      return 1;
    }
  }
  return 0;
}
template <class C>
const C *char_traits_find(const C *chars, size_t n, const C &c) {
  for (size_t i = 0; i < n; ++i) {
    if (chars[i] == c) {
      return chars + i;
    }
  }
  return nullptr;
}
template <class C> C *char_traits_copy(C *to, const C *from, size_t n) {
  for (size_t i = 0; i < n; ++i) {
    to[i] = from[i];
  }
  return to;
}
template <class C> void char_traits_assign(C &to, const C &from) { to = from; }
template <class C> C *char_traits_assign(C *to, size_t n, C c) {
  for (size_t i = 0; i < n; ++i) {
    to[i] = c;
  }
  return to;
}
template <class C> C *char_traits_move(C *to, const C *from, size_t n) {
  if (to != from) {
    std::vector<C> chars(from, from + n);
    for (size_t i = 0; i < n; ++i) {
      to[i] = chars[i];
    }
  }
  return to;
}
template <class C>
constexpr typename std::char_traits<C>::int_type char_traits_eof() {
  return static_cast<typename std::char_traits<C>::int_type>(-1);
}
template <class C>
typename std::char_traits<C>::int_type char_traits_to_int_type(const C &c) {
  if constexpr (std::is_same<C, char>::value) {
    return static_cast<unsigned char>(c);
  } else if constexpr (std::is_same<C, char16_t>::value) {
    // The one of the end isn't a character.
    return c == char16_t(0xffff) ? 0xfffd : c;
  } else {
    return static_cast<typename std::char_traits<C>::int_type>(c);
  }
}
template <class C>
C char_traits_to_char_type(const typename std::char_traits<C>::int_type &c) {
  return static_cast<C>(c);
}
template <class C>
bool char_traits_eq_int_type(const typename std::char_traits<C>::int_type &a,
                             const typename std::char_traits<C>::int_type &b) {
  return a == b;
}
template <class C>
typename std::char_traits<C>::int_type
char_traits_not_eof(const typename std::char_traits<C>::int_type &c) {
  typedef typename std::char_traits<C>::int_type Int;
  return c == static_cast<Int>(-1) ? Int(0) : c;
}

// The members that have rules, in a program that catches exceptions.
template <class C, class T, class A>
C &throwing_basic_string_at(std::basic_string<C, T, A> &self, size_t pos) {
  if (pos >= self.size()) {
    std::__throw_out_of_range(
        ("basic_string::at: __n (which is " + std::to_string(pos) +
         ") >= this->size() (which is " + std::to_string(self.size()) + ")")
            .c_str());
  }
  return self[pos];
}
template <class C, class T, class A>
const C &throwing_basic_string_at(const std::basic_string<C, T, A> &self,
                                  size_t pos) {
  if (pos >= self.size()) {
    std::__throw_out_of_range(
        ("basic_string::at: __n (which is " + std::to_string(pos) +
         ") >= this->size() (which is " + std::to_string(self.size()) + ")")
            .c_str());
  }
  return self[pos];
}
template <class C, class T, class A>
void check_position(const std::basic_string<C, T, A> &self, size_t pos,
                    const char *name) {
  if (pos > self.size()) {
    std::__throw_out_of_range((std::string("basic_string::") + name +
                               ": __pos (which is " + std::to_string(pos) +
                               ") > this->size() (which is " +
                               std::to_string(self.size()) + ")")
                                  .c_str());
  }
}
template <class C, class T, class A>
std::basic_string<C, T, A>
throwing_basic_string_substr(const std::basic_string<C, T, A> &self,
                             size_t pos = 0,
                             size_t n = std::basic_string<C, T, A>::npos) {
  cpp2rust_library::check_position(self, pos, "substr");
  return self.substr(pos, n);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_erase(std::basic_string<C, T, A> &self, size_t pos = 0,
                            size_t n = std::basic_string<C, T, A>::npos) {
  cpp2rust_library::check_position(self, pos, "erase");
  return self.erase(pos, n);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                             const std::basic_string<C, T, A> &other) {
  cpp2rust_library::check_position(self, pos, "insert");
  return self.insert(pos, other);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                             const C *other) {
  cpp2rust_library::check_position(self, pos, "insert");
  return self.insert(pos, other);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                             const C *other, size_t n) {
  cpp2rust_library::check_position(self, pos, "insert");
  return self.insert(pos, other, n);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_insert(std::basic_string<C, T, A> &self, size_t pos,
                             size_t n, C c) {
  cpp2rust_library::check_position(self, pos, "insert");
  return self.insert(pos, n, c);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_replace(std::basic_string<C, T, A> &self, size_t pos,
                              size_t n,
                              const std::basic_string<C, T, A> &other) {
  cpp2rust_library::check_position(self, pos, "replace");
  return self.replace(pos, n, other);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_replace(std::basic_string<C, T, A> &self, size_t pos,
                              size_t n, const C *other) {
  cpp2rust_library::check_position(self, pos, "replace");
  return self.replace(pos, n, other);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_replace(std::basic_string<C, T, A> &self, size_t pos,
                              size_t n, const C *other, size_t count) {
  cpp2rust_library::check_position(self, pos, "replace");
  return self.replace(pos, n, other, count);
}
template <class C, class T, class A>
std::basic_string<C, T, A> &
throwing_basic_string_replace(std::basic_string<C, T, A> &self, size_t pos,
                              size_t n, size_t count, C c) {
  cpp2rust_library::check_position(self, pos, "replace");
  return self.replace(pos, n, count, c);
}
template <class C, class T, class A>
int throwing_basic_string_compare(const std::basic_string<C, T, A> &self,
                                  size_t pos, size_t n,
                                  const std::basic_string<C, T, A> &other) {
  cpp2rust_library::check_position(self, pos, "compare");
  return self.compare(pos, n, other);
}
template <class C, class T, class A>
int throwing_basic_string_compare(const std::basic_string<C, T, A> &self,
                                  size_t pos, size_t n, const C *other) {
  cpp2rust_library::check_position(self, pos, "compare");
  return self.compare(pos, n, other);
}
template <class C, class T, class A>
int throwing_basic_string_compare(const std::basic_string<C, T, A> &self,
                                  size_t pos, size_t n, const C *other,
                                  size_t count) {
  cpp2rust_library::check_position(self, pos, "compare");
  return self.compare(pos, n, other, count);
}
// More than the address space holds can't be allocated.
template <class C> void check_memory_of_string(size_t n) {
  if (n > (size_t(1) << 47) / sizeof(C)) {
    std::__throw_bad_alloc();
  }
}

template <class C, class T, class A>
std::basic_string<C, T, A>
throwing_basic_string_construct(size_t n, C c, const A &allocator = A()) {
  if (n >= static_cast<size_t>(__PTRDIFF_MAX__) / sizeof(C)) {
    std::__throw_length_error("basic_string::_M_create");
  }
  check_memory_of_string<C>(n);
  return std::basic_string<C, T, A>(n, c, allocator);
}
template <class C, class T, class A>
void throwing_basic_string_resize(std::basic_string<C, T, A> &self, size_t n) {
  if (n > self.max_size()) {
    std::__throw_length_error("basic_string::_M_replace_aux");
  }
  check_memory_of_string<C>(n);
  self.resize(n);
}
template <class C, class T, class A>
void throwing_basic_string_resize(std::basic_string<C, T, A> &self, size_t n,
                                  C c) {
  if (n > self.max_size()) {
    std::__throw_length_error("basic_string::_M_replace_aux");
  }
  check_memory_of_string<C>(n);
  self.resize(n, c);
}
template <class C, class T, class A>
void throwing_basic_string_reserve(std::basic_string<C, T, A> &self, size_t n) {
  if (n > self.max_size()) {
    std::__throw_length_error("basic_string::_M_create");
  }
  check_memory_of_string<C>(n);
  self.reserve(n);
}
