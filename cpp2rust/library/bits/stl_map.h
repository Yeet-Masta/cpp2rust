// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [map], of the comparisons that have no translation rules.
#ifndef CPP2RUST_LIBRARY_STL_MAP_H
#define CPP2RUST_LIBRARY_STL_MAP_H 1

#include <bits/cpp2rust_tree.h>
#include <bits/functexcept.h>
#include_next <bits/stl_map.h>

// Not a system header, even if one includes it.
# 15 "bits/stl_map.h"
namespace std {
template <class Compare, class Key> struct __cpp2rust_is_less : false_type {};
template <class Key> struct __cpp2rust_is_less<less<Key>, Key> : true_type {};

// The maps that aren't of std::less<Key>, which have translation rules.
template <class Key, class T, class Compare>
class map<Key, T, Compare,
          typename enable_if<!__cpp2rust_is_less<Compare, Key>::value,
                             allocator<pair<const Key, T>>>::type>
    : public __cpp2rust_tree<Key, pair<const Key, T>,
                             __cpp2rust_key_of_map<Key, T>, Compare, true> {
  typedef __cpp2rust_tree<Key, pair<const Key, T>,
                          __cpp2rust_key_of_map<Key, T>, Compare, true>
      Base;

public:
  typedef T mapped_type;

  class value_compare {
  public:
    explicit value_compare(Compare compare) : compare_(compare) {}
    bool operator()(const pair<const Key, T> &a,
                    const pair<const Key, T> &b) const {
      return compare_(a.first, b.first);
    }

  private:
    Compare compare_;
  };

  map() : Base() {}
  using Base::Base;
  using Base::operator=;
  value_compare value_comp() const { return value_compare(this->compare_); }

  T &operator[](const Key &key) { return try_emplace(key).first->second; }
  T &operator[](Key &&key) { return try_emplace(std::move(key)).first->second; }
  T &at(const Key &key) {
    typename Base::iterator position = this->find(key);
    if (position == this->end()) {
      __throw_out_of_range("map::at");
    }
    return position->second;
  }
  const T &at(const Key &key) const {
    typename Base::const_iterator position = this->find(key);
    if (position == this->end()) {
      __throw_out_of_range("map::at");
    }
    return position->second;
  }

  template <class... Args>
  pair<typename Base::iterator, bool> try_emplace(const Key &key,
                                                  Args &&...args) {
    typename Base::iterator position = this->find(key);
    if (position != this->end()) {
      return pair<typename Base::iterator, bool>(position, false);
    }
    return this->emplace(key, T(std::forward<Args>(args)...));
  }
  template <class... Args>
  pair<typename Base::iterator, bool> try_emplace(Key &&key, Args &&...args) {
    typename Base::iterator position = this->find(key);
    if (position != this->end()) {
      return pair<typename Base::iterator, bool>(position, false);
    }
    return this->emplace(std::move(key), T(std::forward<Args>(args)...));
  }
  template <class U>
  pair<typename Base::iterator, bool> insert_or_assign(const Key &key,
                                                       U &&value) {
    typename Base::iterator position = this->find(key);
    if (position != this->end()) {
      position->second = std::forward<U>(value);
      return pair<typename Base::iterator, bool>(position, false);
    }
    return this->emplace(key, std::forward<U>(value));
  }
  template <class U>
  pair<typename Base::iterator, bool> insert_or_assign(Key &&key, U &&value) {
    typename Base::iterator position = this->find(key);
    if (position != this->end()) {
      position->second = std::forward<U>(value);
      return pair<typename Base::iterator, bool>(position, false);
    }
    return this->emplace(std::move(key), std::forward<U>(value));
  }
};

// Those of all the maps.
template <class K, class T, class C>
bool operator==(const map<K, T, C, allocator<pair<const K, T>>> &a,
                const map<K, T, C, allocator<pair<const K, T>>> &b) {
  return a.size() == b.size() && std::__cpp2rust_equal(a, b);
}
#if __cplusplus >= 202002L
template <class K, class T, class C>
__cpp2rust_order<pair<const K, T>>
operator<=>(const map<K, T, C, allocator<pair<const K, T>>> &a,
            const map<K, T, C, allocator<pair<const K, T>>> &b) {
  return std::__cpp2rust_compare(a, b);
}
template <class K, class T, class C, class Predicate>
size_t erase_if(map<K, T, C, allocator<pair<const K, T>>> &self,
                Predicate predicate) {
  size_t size = self.size();
  typename map<K, T, C, allocator<pair<const K, T>>>::iterator position =
      self.begin();
  while (position != self.end()) {
    if (predicate(*position)) {
      position = self.erase(position);
    } else {
      ++position;
    }
  }
  return size - self.size();
}
#else
template <class K, class T, class C>
bool operator!=(const map<K, T, C, allocator<pair<const K, T>>> &a,
                const map<K, T, C, allocator<pair<const K, T>>> &b) {
  return !(a == b);
}
template <class K, class T, class C>
bool operator<(const map<K, T, C, allocator<pair<const K, T>>> &a,
               const map<K, T, C, allocator<pair<const K, T>>> &b) {
  return std::__cpp2rust_less(a, b);
}
template <class K, class T, class C>
bool operator>(const map<K, T, C, allocator<pair<const K, T>>> &a,
               const map<K, T, C, allocator<pair<const K, T>>> &b) {
  return std::__cpp2rust_less(b, a);
}
template <class K, class T, class C>
bool operator<=(const map<K, T, C, allocator<pair<const K, T>>> &a,
                const map<K, T, C, allocator<pair<const K, T>>> &b) {
  return !std::__cpp2rust_less(b, a);
}
template <class K, class T, class C>
bool operator>=(const map<K, T, C, allocator<pair<const K, T>>> &a,
                const map<K, T, C, allocator<pair<const K, T>>> &b) {
  return !std::__cpp2rust_less(a, b);
}
#endif
} // namespace std

#endif
