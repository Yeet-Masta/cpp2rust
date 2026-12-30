// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::basic_string that have no translation rule. A use of the
// member f is redirected to the basic_string_f below with the same parameters,
// after the object; see rules/algorithm/library.h.
//
// Those that take the characters of another string copy them first where they
// may be those of the string that is modified.
#include <algorithm>
#include <cstdlib>
#include <initializer_list>
#include <string>
#include <type_traits>
#include <utility>

// [string.cons]. The template arguments of the string are explicit.
template <class C, class T, class A>
std::basic_string<C, T, A>
basic_string_construct(const std::basic_string<C, T, A> &other, size_t pos,
                       const A & = A()) {
  if (pos > other.size()) {
    abort();
  }
  return std::basic_string<C, T, A>(other.data() + pos, other.size() - pos);
}
template <class C, class T, class A>
std::basic_string<C, T, A>
basic_string_construct(const std::basic_string<C, T, A> &other, size_t pos,
                       size_t n) {
  if (pos > other.size()) {
    abort();
  }
  return std::basic_string<C, T, A>(other.data() + pos,
                                    std::min(n, other.size() - pos));
}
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

// [string.capacity]
template <class C, class T, class A>
size_t basic_string_max_size(const std::basic_string<C, T, A> &) {
  return static_cast<size_t>(-1) / 2 / sizeof(C) - 1;
}
template <class C, class T, class A>
size_t basic_string_capacity(const std::basic_string<C, T, A> &self) {
  return std::max<size_t>(self.size(), 15);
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
    abort();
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

// [string.copy], [string.swap]
template <class C, class T, class A>
size_t basic_string_copy(const std::basic_string<C, T, A> &self, C *to,
                         size_t n, size_t pos = 0) {
  if (pos > self.size()) {
    abort();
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
  double value = strtod(begin, &after);
  if (after == begin) {
    abort();
  }
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
long stol(const std::string &string, size_t *end = nullptr, int base = 10) {
  const char *begin = string.c_str();
  char *after = nullptr;
  long value = strtol(begin, &after, base);
  if (after == begin) {
    abort();
  }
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
  long long value = strtoll(begin, &after, base);
  if (after == begin) {
    abort();
  }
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
  unsigned long value = strtoul(begin, &after, base);
  if (after == begin) {
    abort();
  }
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
  unsigned long long value = strtoull(begin, &after, base);
  if (after == begin) {
    abort();
  }
  if (end != nullptr) {
    *end = after - begin;
  }
  return value;
}
template <class = void>
int stoi(const std::string &string, size_t *end = nullptr, int base = 10) {
  long value = std::stol(string, end, base);
  if (value != static_cast<int>(value)) {
    abort();
  }
  return static_cast<int>(value);
}
template <class = void>
float stof(const std::string &string, size_t *end = nullptr) {
  return static_cast<float>(std::stod(string, end));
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
basic_string_replace(std::basic_string<C, T, A> &self, size_t pos, size_t n,
                     const std::basic_string_view<C, T> &view) {
  return self.replace(pos, n, std::basic_string<C, T, A>(view));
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
