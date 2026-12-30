// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [insert.iterators], instead of those of the header of the system.
#ifndef CPP2RUST_LIBRARY_STL_ITERATOR_H
#define CPP2RUST_LIBRARY_STL_ITERATOR_H

// Those that it includes aren't renamed.
#include <bits/cpp_type_traits.h>
#include <bits/move.h>
#include <bits/ptr_traits.h>
#include <bits/stl_iterator_base_types.h>
#include <ext/type_traits.h>
#if __cplusplus >= 202002L
#include <bits/exception_defines.h>
#include <bits/iterator_concepts.h>
#include <bits/stl_construct.h>
#include <compare>
#include <new>
#endif

#define back_insert_iterator __system_back_insert_iterator
#define back_inserter __system_back_inserter
#define front_insert_iterator __system_front_insert_iterator
#define front_inserter __system_front_inserter
#define insert_iterator __system_insert_iterator
#define inserter __system_inserter
#define make_reverse_iterator __system_make_reverse_iterator
#define reverse_iterator __system_reverse_iterator
#include_next <bits/stl_iterator.h>
#undef back_insert_iterator
#undef back_inserter
#undef front_insert_iterator
#undef front_inserter
#undef insert_iterator
#undef inserter
#undef make_reverse_iterator
#undef reverse_iterator

// Not a system header, even if one includes it.
# 43 "bits/stl_iterator.h"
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

template <class It> class reverse_iterator {
public:
  typedef It iterator_type;
  typedef typename iterator_traits<It>::iterator_category iterator_category;
  typedef typename iterator_traits<It>::value_type value_type;
  typedef typename iterator_traits<It>::difference_type difference_type;
  typedef typename iterator_traits<It>::pointer pointer;
  typedef typename iterator_traits<It>::reference reference;

  constexpr reverse_iterator() : base_() {}
  constexpr explicit reverse_iterator(It base) : base_(base) {}
  template <class U, typename enable_if<!is_same<U, It>::value &&
                                            is_convertible<U, It>::value,
                                        int>::type = 0>
  constexpr reverse_iterator(const reverse_iterator<U> &other)
      : base_(other.base()) {}

  constexpr It base() const { return base_; }
  _GLIBCXX17_CONSTEXPR reference operator*() const {
    It position = base_;
    --position;
    return *position;
  }
  _GLIBCXX17_CONSTEXPR pointer operator->() const {
    It position = base_;
    --position;
    return std::addressof(*position);
  }
  _GLIBCXX17_CONSTEXPR reference operator[](difference_type n) const {
    return *(*this + n);
  }

  _GLIBCXX17_CONSTEXPR reverse_iterator &operator++() {
    --base_;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator++(int) {
    reverse_iterator old = *this;
    --base_;
    return old;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator &operator--() {
    ++base_;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator--(int) {
    reverse_iterator old = *this;
    ++base_;
    return old;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator+(difference_type n) const {
    return reverse_iterator(base_ - n);
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator operator-(difference_type n) const {
    return reverse_iterator(base_ + n);
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator &operator+=(difference_type n) {
    base_ -= n;
    return *this;
  }
  _GLIBCXX17_CONSTEXPR reverse_iterator &operator-=(difference_type n) {
    base_ += n;
    return *this;
  }

private:
  It base_;
};

template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator==(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return a.base() == b.base();
}
#if __cplusplus < 202002L
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator!=(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return a.base() != b.base();
}
#endif
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator<(const reverse_iterator<It> &a,
                                    const reverse_iterator<U> &b) {
  return b.base() < a.base();
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator>(const reverse_iterator<It> &a,
                                    const reverse_iterator<U> &b) {
  return a.base() < b.base();
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator<=(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return !(a.base() < b.base());
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR bool operator>=(const reverse_iterator<It> &a,
                                     const reverse_iterator<U> &b) {
  return !(b.base() < a.base());
}
template <class It, class U>
_GLIBCXX17_CONSTEXPR typename reverse_iterator<It>::difference_type
operator-(const reverse_iterator<It> &a, const reverse_iterator<U> &b) {
  return b.base() - a.base();
}
template <class It>
reverse_iterator<It> operator+(typename reverse_iterator<It>::difference_type n,
                               const reverse_iterator<It> &it) {
  return it + n;
}
template <class It>
_GLIBCXX17_CONSTEXPR reverse_iterator<It> make_reverse_iterator(It it) {
  return reverse_iterator<It>(it);
}
} // namespace std

#endif
