// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [map]
#ifndef CPP2RUST_LIBRARY_STL_MAP_H
#define CPP2RUST_LIBRARY_STL_MAP_H 1

#include <bits/cpp2rust_tree.h>
#include <bits/functexcept.h>

// Not a system header, even if one includes it.
# 14 "bits/stl_map.h"
namespace std {
template <class Key, class T, class Compare = less<Key>,
          class Alloc = allocator<pair<const Key, T>>>
class map : public __cpp2rust_tree<Key, pair<const Key, T>,
                                   __cpp2rust_key_of_map<Key, T>, Compare,
                                   Alloc, true> {
  typedef __cpp2rust_tree<Key, pair<const Key, T>,
                          __cpp2rust_key_of_map<Key, T>, Compare, Alloc, true>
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
  void swap(map &other) noexcept { Base::swap(other); }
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

  using Base::emplace;
  // With a key, or a number that is converted to one, there is no value to
  // construct if the map has it.
  template <
      class K, class U,
      typename enable_if<
          is_same<typename remove_cv<typename remove_reference<K>::type>::type,
                  Key>::value,
          int>::type = 0>
  pair<typename Base::iterator, bool> emplace(K &&key, U &&value) {
    return __try_emplace(std::forward<K>(key), std::forward<U>(value));
  }
  template <class K, class U,
            typename enable_if<
                is_scalar<Key>::value &&
                    is_scalar<typename remove_reference<K>::type>::value &&
                    is_convertible<K, Key>::value &&
                    !is_same<typename remove_cv<
                                 typename remove_reference<K>::type>::type,
                             Key>::value,
                int>::type = 0>
  pair<typename Base::iterator, bool> emplace(K &&key, U &&value) {
    return __try_emplace(static_cast<Key>(std::forward<K>(key)),
                         std::forward<U>(value));
  }

  template <class... Args>
  pair<typename Base::iterator, bool> try_emplace(const Key &key,
                                                  Args &&...args) {
    return __try_emplace(key, std::forward<Args>(args)...);
  }
  template <class... Args>
  pair<typename Base::iterator, bool> try_emplace(Key &&key, Args &&...args) {
    return __try_emplace(std::move(key), std::forward<Args>(args)...);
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
  // The hints aren't needed.
  template <class... Args>
  typename Base::iterator try_emplace(typename Base::const_iterator,
                                      const Key &key, Args &&...args) {
    return __try_emplace(key, std::forward<Args>(args)...).first;
  }
  template <class... Args>
  typename Base::iterator try_emplace(typename Base::const_iterator, Key &&key,
                                      Args &&...args) {
    return __try_emplace(std::move(key), std::forward<Args>(args)...).first;
  }
  template <class U>
  typename Base::iterator insert_or_assign(typename Base::const_iterator,
                                           const Key &key, U &&value) {
    return insert_or_assign(key, std::forward<U>(value)).first;
  }
  template <class U>
  typename Base::iterator insert_or_assign(typename Base::const_iterator,
                                           Key &&key, U &&value) {
    return insert_or_assign(std::move(key), std::forward<U>(value)).first;
  }

private:
  template <class K, class... Args>
  pair<typename Base::iterator, bool> __try_emplace(K &&key, Args &&...args) {
    __cpp2rust_tree_link *parent = this->__unique_parent(key);
    if (parent == nullptr) {
      return pair<typename Base::iterator, bool>(this->lower_bound(key), false);
    }
    return pair<typename Base::iterator, bool>(
        this->__attach(parent,
                       this->__new(__cpp2rust_mapped(), std::forward<K>(key),
                                   std::forward<Args>(args)...)),
        true);
  }
};

#if __cpp_deduction_guides >= 201606
template <class Key, class T, class Compare = less<Key>,
          class Alloc = allocator<pair<const Key, T>>,
          typename = _RequireNotAllocator<Compare>,
          typename = _RequireAllocator<Alloc>>
map(initializer_list<pair<Key, T>>, Compare = Compare(), Alloc = Alloc())
    -> map<Key, T, Compare, Alloc>;
template <class Key, class T, class Alloc, typename = _RequireAllocator<Alloc>>
map(initializer_list<pair<Key, T>>, Alloc) -> map<Key, T, less<Key>, Alloc>;
template <class It, class Compare = less<__iter_key_t<It>>,
          class Alloc = allocator<__iter_to_alloc_t<It>>,
          __cpp2rust_enable_iterator<It> = 0,
          typename = _RequireNotAllocator<Compare>,
          typename = _RequireAllocator<Alloc>>
map(It, It, Compare = Compare(), Alloc = Alloc())
    -> map<__iter_key_t<It>, __iter_val_t<It>, Compare, Alloc>;
template <class It, class Alloc, __cpp2rust_enable_iterator<It> = 0,
          typename = _RequireAllocator<Alloc>>
map(It, It, Alloc)
    -> map<__iter_key_t<It>, __iter_val_t<It>, less<__iter_key_t<It>>, Alloc>;
#endif

template <class K, class T, class C, class A>
bool operator==(const map<K, T, C, A> &a, const map<K, T, C, A> &b) {
  return a.size() == b.size() && std::__cpp2rust_equal(a, b);
}
template <class K, class T, class C, class A>
void swap(map<K, T, C, A> &a, map<K, T, C, A> &b) noexcept {
  a.swap(b);
}
#if __cplusplus >= 202002L
template <class K, class T, class C, class A>
__cpp2rust_order<pair<const K, T>> operator<=>(const map<K, T, C, A> &a,
                                               const map<K, T, C, A> &b) {
  return std::__cpp2rust_compare(a, b);
}
#else
template <class K, class T, class C, class A>
bool operator!=(const map<K, T, C, A> &a, const map<K, T, C, A> &b) {
  return !(a == b);
}
template <class K, class T, class C, class A>
bool operator<(const map<K, T, C, A> &a, const map<K, T, C, A> &b) {
  return std::__cpp2rust_less(a, b);
}
template <class K, class T, class C, class A>
bool operator>(const map<K, T, C, A> &a, const map<K, T, C, A> &b) {
  return std::__cpp2rust_less(b, a);
}
template <class K, class T, class C, class A>
bool operator<=(const map<K, T, C, A> &a, const map<K, T, C, A> &b) {
  return !std::__cpp2rust_less(b, a);
}
template <class K, class T, class C, class A>
bool operator>=(const map<K, T, C, A> &a, const map<K, T, C, A> &b) {
  return !std::__cpp2rust_less(a, b);
}
#endif
} // namespace std

#endif
