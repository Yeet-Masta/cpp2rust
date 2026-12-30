// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::map that have no translation rule; see
// rules/string/library.h. The maps with a comparison other than std::less are
// translated from cpp2rust/library/bits/stl_map.h instead.
#include <algorithm>
#include <initializer_list>
#include <map>
#include <type_traits>
#include <utility>

// [map.cons]. The template arguments of the map are explicit.
template <class K, class T, class C, class A>
std::map<K, T, C, A> map_construct(
    std::initializer_list<typename std::map<K, T, C, A>::value_type> list,
    const C & = C(), const A & = A()) {
  std::map<K, T, C, A> map;
  for (const typename std::map<K, T, C, A>::value_type &value : list) {
    map.insert(value);
  }
  return map;
}
template <class K, class T, class C, class A, class It>
std::map<K, T, C, A> map_construct(It first, It last) {
  std::map<K, T, C, A> map;
  for (; first != last; ++first) {
    map.insert(*first);
  }
  return map;
}
template <class K, class T, class C, class A>
std::map<K, T, C, A> &map_operator_Equal(
    std::map<K, T, C, A> &self,
    std::initializer_list<typename std::map<K, T, C, A>::value_type> list) {
  self.clear();
  self.insert(list.begin(), list.end());
  return self;
}

// [map.iterators]
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::reverse_iterator
map_rbegin(std::map<K, T, C, A> &self) {
  return typename std::map<K, T, C, A>::reverse_iterator(self.end());
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::const_reverse_iterator
map_rbegin(const std::map<K, T, C, A> &self) {
  return typename std::map<K, T, C, A>::const_reverse_iterator(self.end());
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::const_reverse_iterator
map_crbegin(const std::map<K, T, C, A> &self) {
  return typename std::map<K, T, C, A>::const_reverse_iterator(self.end());
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::reverse_iterator
map_rend(std::map<K, T, C, A> &self) {
  return typename std::map<K, T, C, A>::reverse_iterator(self.begin());
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::const_reverse_iterator
map_rend(const std::map<K, T, C, A> &self) {
  return typename std::map<K, T, C, A>::const_reverse_iterator(self.begin());
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::const_reverse_iterator
map_crend(const std::map<K, T, C, A> &self) {
  return typename std::map<K, T, C, A>::const_reverse_iterator(self.begin());
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::const_iterator
map_cbegin(const std::map<K, T, C, A> &self) {
  return self.begin();
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::const_iterator
map_cend(const std::map<K, T, C, A> &self) {
  return self.end();
}

// [map.capacity]
template <class K, class T, class C, class A>
bool map_empty(const std::map<K, T, C, A> &self) {
  return self.size() == 0;
}
template <class K, class T, class C, class A>
size_t map_max_size(const std::map<K, T, C, A> &) {
  return static_cast<size_t>(-1) / 2 /
         (sizeof(typename std::map<K, T, C, A>::value_type) + 32);
}

// [map.modifiers]
template <class K, class T, class C, class A>
std::pair<typename std::map<K, T, C, A>::iterator, bool>
map_insert(std::map<K, T, C, A> &self,
           const typename std::map<K, T, C, A>::value_type &value) {
  return self.emplace(value.first, value.second);
}
template <class K, class T, class C, class A>
std::pair<typename std::map<K, T, C, A>::iterator, bool>
map_insert(std::map<K, T, C, A> &self,
           typename std::map<K, T, C, A>::value_type &&value) {
  return self.emplace(value.first, std::move(value.second));
}
template <
    class K, class T, class C, class A, class P,
    class = typename std::enable_if<
        !std::is_same<P, typename std::map<K, T, C, A>::value_type>::value &&
        !std::is_same<
            P, const typename std::map<K, T, C, A>::value_type &>::value>::type>
std::pair<typename std::map<K, T, C, A>::iterator, bool>
map_insert(std::map<K, T, C, A> &self, P &&value) {
  return self.emplace(std::forward<P>(value));
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::iterator
map_insert(std::map<K, T, C, A> &self,
           typename std::map<K, T, C, A>::const_iterator hint,
           const typename std::map<K, T, C, A>::value_type &value) {
  return self.emplace_hint(hint, value.first, value.second);
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::iterator
map_insert(std::map<K, T, C, A> &self,
           typename std::map<K, T, C, A>::const_iterator hint,
           typename std::map<K, T, C, A>::value_type &&value) {
  return self.emplace_hint(hint, value.first, std::move(value.second));
}
template <class K, class T, class C, class A, class It>
void map_insert(std::map<K, T, C, A> &self, It first, It last) {
  for (; first != last; ++first) {
    self.insert(*first);
  }
}
template <class K, class T, class C, class A>
void map_insert(
    std::map<K, T, C, A> &self,
    std::initializer_list<typename std::map<K, T, C, A>::value_type> list) {
  self.insert(list.begin(), list.end());
}
template <class K, class T, class C, class A, class U>
std::pair<typename std::map<K, T, C, A>::iterator, bool>
map_insert_or_assign(std::map<K, T, C, A> &self, const K &key, U &&value) {
  typename std::map<K, T, C, A>::iterator position = self.find(key);
  if (position == self.end()) {
    return self.emplace(key, std::forward<U>(value));
  }
  position->second = std::forward<U>(value);
  return std::pair<typename std::map<K, T, C, A>::iterator, bool>(position,
                                                                  false);
}
template <class K, class T, class C, class A, class U>
std::pair<typename std::map<K, T, C, A>::iterator, bool>
map_insert_or_assign(std::map<K, T, C, A> &self, K &&key, U &&value) {
  typename std::map<K, T, C, A>::iterator position = self.find(key);
  if (position == self.end()) {
    return self.emplace(std::move(key), std::forward<U>(value));
  }
  position->second = std::forward<U>(value);
  return std::pair<typename std::map<K, T, C, A>::iterator, bool>(position,
                                                                  false);
}
template <class K, class T, class C, class A, class... Args>
std::pair<typename std::map<K, T, C, A>::iterator, bool>
map_try_emplace(std::map<K, T, C, A> &self, K &&key, Args &&...args) {
  typename std::map<K, T, C, A>::iterator position = self.find(key);
  if (position != self.end()) {
    return std::pair<typename std::map<K, T, C, A>::iterator, bool>(position,
                                                                    false);
  }
  return self.emplace(std::move(key), T(std::forward<Args>(args)...));
}
template <class K, class T, class C, class A>
typename std::map<K, T, C, A>::iterator
map_erase(std::map<K, T, C, A> &self,
          typename std::map<K, T, C, A>::const_iterator first,
          typename std::map<K, T, C, A>::const_iterator last) {
  while (first != last) {
    first = self.erase(first);
  }
  return first == self.cend() ? self.end() : self.find(first->first);
}
template <class K, class T, class C, class A>
void map_clear(std::map<K, T, C, A> &self) {
  while (!self.empty()) {
    self.erase(self.begin());
  }
}
template <class K, class T, class C, class A>
void map_swap(std::map<K, T, C, A> &self, std::map<K, T, C, A> &other) {
  std::swap(self, other);
}
template <class K, class T, class C, class A>
void map_merge(std::map<K, T, C, A> &self, std::map<K, T, C, A> &source) {
  typename std::map<K, T, C, A>::iterator position = source.begin();
  while (position != source.end()) {
    if (self.count(position->first) == 0) {
      self.emplace(position->first, std::move(position->second));
      position = source.erase(position);
    } else {
      ++position;
    }
  }
}

// [map.ops]
template <class K, class T, class C, class A>
size_t map_count(const std::map<K, T, C, A> &self, const K &key) {
  return self.find(key) == self.end() ? 0 : 1;
}
template <class K, class T, class C, class A>
bool map_contains(const std::map<K, T, C, A> &self, const K &key) {
  return self.find(key) != self.end();
}
template <class K, class T, class C, class A>
std::pair<typename std::map<K, T, C, A>::iterator,
          typename std::map<K, T, C, A>::iterator>
map_equal_range(std::map<K, T, C, A> &self, const K &key) {
  return std::pair<typename std::map<K, T, C, A>::iterator,
                   typename std::map<K, T, C, A>::iterator>(
      self.lower_bound(key), self.upper_bound(key));
}
template <class K, class T, class C, class A>
std::pair<typename std::map<K, T, C, A>::const_iterator,
          typename std::map<K, T, C, A>::const_iterator>
map_equal_range(const std::map<K, T, C, A> &self, const K &key) {
  return std::pair<typename std::map<K, T, C, A>::const_iterator,
                   typename std::map<K, T, C, A>::const_iterator>(
      self.lower_bound(key), self.upper_bound(key));
}
template <class K, class T, class C, class A>
C map_key_comp(const std::map<K, T, C, A> &) {
  return C();
}

template <class K, class T, class L, class A>
T &throwing_map_at(std::map<K, T, L, A> &self, const K &key) {
  auto it = self.find(key);
  if (it == self.end()) {
    std::__throw_out_of_range("map::at");
  }
  return it->second;
}

template <class K, class T, class L, class A>
const T &throwing_map_at(const std::map<K, T, L, A> &self, const K &key) {
  auto it = self.find(key);
  if (it == self.end()) {
    std::__throw_out_of_range("map::at");
  }
  return it->second;
}
