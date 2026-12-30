// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [insert.iterators], instead of those of the header of the system.
#ifndef CPP2RUST_LIBRARY_STL_ITERATOR_H
#define CPP2RUST_LIBRARY_STL_ITERATOR_H

#define back_insert_iterator __system_back_insert_iterator
#define back_inserter __system_back_inserter
#define front_insert_iterator __system_front_insert_iterator
#define front_inserter __system_front_inserter
#define insert_iterator __system_insert_iterator
#define inserter __system_inserter
#include_next <bits/stl_iterator.h>
#undef back_insert_iterator
#undef back_inserter
#undef front_insert_iterator
#undef front_inserter
#undef insert_iterator
#undef inserter

// Not a system header, even if one includes it.
# 25 "bits/stl_iterator.h"
namespace std {
#if __cplusplus >= 202002L
typedef ptrdiff_t __cpp2rust_insert_difference;
#else
typedef void __cpp2rust_insert_difference;
#endif

template <class Container> class back_insert_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
  typedef __cpp2rust_insert_difference difference_type;
  typedef void pointer;
  typedef void reference;
  typedef Container container_type;

  explicit back_insert_iterator(Container &container)
      : container_(&container) {}

  back_insert_iterator &operator=(const typename Container::value_type &value) {
    container_->push_back(value);
    return *this;
  }
  back_insert_iterator &operator=(typename Container::value_type &&value) {
    container_->push_back(std::move(value));
    return *this;
  }
  back_insert_iterator &operator*() { return *this; }
  back_insert_iterator &operator++() { return *this; }
  back_insert_iterator operator++(int) { return *this; }

private:
  Container *container_;
};

template <class Container>
back_insert_iterator<Container> back_inserter(Container &container) {
  return back_insert_iterator<Container>(container);
}

template <class Container> class front_insert_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
  typedef __cpp2rust_insert_difference difference_type;
  typedef void pointer;
  typedef void reference;
  typedef Container container_type;

  explicit front_insert_iterator(Container &container)
      : container_(&container) {}

  front_insert_iterator &
  operator=(const typename Container::value_type &value) {
    container_->push_front(value);
    return *this;
  }
  front_insert_iterator &operator=(typename Container::value_type &&value) {
    container_->push_front(std::move(value));
    return *this;
  }
  front_insert_iterator &operator*() { return *this; }
  front_insert_iterator &operator++() { return *this; }
  front_insert_iterator operator++(int) { return *this; }

private:
  Container *container_;
};

template <class Container>
front_insert_iterator<Container> front_inserter(Container &container) {
  return front_insert_iterator<Container>(container);
}

template <class Container> class insert_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
  typedef __cpp2rust_insert_difference difference_type;
  typedef void pointer;
  typedef void reference;
  typedef Container container_type;

  insert_iterator(Container &container, typename Container::iterator position)
      : container_(&container), position_(position) {}

  insert_iterator &operator=(const typename Container::value_type &value) {
    position_ = container_->insert(position_, value);
    ++position_;
    return *this;
  }
  insert_iterator &operator=(typename Container::value_type &&value) {
    position_ = container_->insert(position_, std::move(value));
    ++position_;
    return *this;
  }
  insert_iterator &operator*() { return *this; }
  insert_iterator &operator++() { return *this; }
  insert_iterator &operator++(int) { return *this; }

private:
  Container *container_;
  typename Container::iterator position_;
};

template <class Container>
insert_iterator<Container> inserter(Container &container,
                                    typename Container::iterator position) {
  return insert_iterator<Container>(container, position);
}
} // namespace std

#endif
