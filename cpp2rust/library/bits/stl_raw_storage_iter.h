// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The iterator that constructs the objects that are assigned to it.
#ifndef _STL_RAW_STORAGE_ITERATOR_H
#define _STL_RAW_STORAGE_ITERATOR_H 1

#include <bits/move.h>
#include <bits/stl_iterator_base_types.h>
#include <new>

// Not a system header, even if one includes it.
# 15 "bits/stl_raw_storage_iter.h"
namespace std {
// [depr.storage.iterator]
template <class It, class T> class raw_storage_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
#if __cplusplus > 201703L
  typedef ptrdiff_t difference_type;
#else
  typedef void difference_type;
#endif
  typedef void pointer;
  typedef void reference;

  explicit raw_storage_iterator(It it) : it_(it) {}
  raw_storage_iterator &operator*() { return *this; }
  raw_storage_iterator &operator=(const T &value) {
    ::new (static_cast<void *>(std::__addressof(*it_))) T(value);
    return *this;
  }
#if __cplusplus >= 201103L
  raw_storage_iterator &operator=(T &&value) {
    ::new (static_cast<void *>(std::__addressof(*it_))) T(std::move(value));
    return *this;
  }
#endif
  raw_storage_iterator &operator++() {
    ++it_;
    return *this;
  }
  raw_storage_iterator operator++(int) {
    raw_storage_iterator old = *this;
    ++it_;
    return old;
  }
  It base() const { return it_; }

private:
  It it_;
};
} // namespace std
#endif
