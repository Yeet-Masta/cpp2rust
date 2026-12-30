// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [multimap].
#ifndef _STL_MULTIMAP_H
#define _STL_MULTIMAP_H 1

#include <bits/cpp2rust_tree.h>

// Not a system header, even if one includes it.
# 13 "bits/stl_multimap.h"
namespace std {
template <class Key, class T, class Compare = less<Key>,
          class Alloc = allocator<pair<const Key, T>>>
class multimap
    : public __cpp2rust_tree<Key, pair<const Key, T>,
                             __cpp2rust_key_of_map<Key, T>, Compare, false> {
  typedef __cpp2rust_tree<Key, pair<const Key, T>,
                          __cpp2rust_key_of_map<Key, T>, Compare, false>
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

  multimap() : Base() {}
  using Base::Base;
  using Base::operator=;
  value_compare value_comp() const { return value_compare(this->compare_); }
};

__CPP2RUST_COMPARE(multimap,
                   __CPP2RUST_LIST(class K, class T, class C, class A),
                   __CPP2RUST_LIST(K, T, C, A))
} // namespace std

#endif
