// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// What the containers written in C++ share.
#ifndef CPP2RUST_LIBRARY_CONTAINER_H
#define CPP2RUST_LIBRARY_CONTAINER_H

#include <bits/cpp2rust_allocator.h>
#include <bits/range_access.h>
#include <bits/refwrap.h>
#include <bits/stl_algobase.h>
#include <bits/stl_function.h>
#include <bits/stl_iterator.h>
#include <bits/stl_pair.h>
#include <bits/stl_uninitialized.h>
#include <cstddef>
#include <initializer_list>
#include <limits>
#include <type_traits>
#if __cplusplus >= 202002L
#include <compare>
#endif

// Not a system header, even if one includes it.
# 27 "bits/cpp2rust_container.h"
namespace std {
template <class T> struct __cpp2rust_key_of_set {
  static const T &key(const T &value) { return value; }
};

template <class K, class T> struct __cpp2rust_key_of_map {
  static const K &key(const pair<const K, T> &value) { return value.first; }
};

template <class It>
using __cpp2rust_enable_iterator = typename enable_if<
    is_convertible<typename iterator_traits<It>::iterator_category,
                   input_iterator_tag>::value,
    int>::type;

// [reverse.iterators], of the bidirectional iterators of these containers.
// [container.node]: the element that extract takes out of a container.
template <class Node, class Value, class Alloc> class __cpp2rust_node_handle {
public:
  typedef Value value_type;
  typedef Alloc allocator_type;

  __cpp2rust_node_handle() noexcept : __node_(nullptr), __allocator_(nullptr) {}
  __cpp2rust_node_handle(Node *node, const Alloc &allocator)
      : __node_(node), __allocator_(new Alloc(allocator)) {}
  __cpp2rust_node_handle(__cpp2rust_node_handle &&other) noexcept
      : __node_(other.__node_), __allocator_(other.__allocator_) {
    other.__node_ = nullptr;
    other.__allocator_ = nullptr;
  }
  __cpp2rust_node_handle &operator=(__cpp2rust_node_handle &&other) noexcept {
    // One that is moved to itself becomes empty.
    __cpp2rust_node_handle taken(std::move(other));
    if (this != &other) {
      swap(taken);
    }
    return *this;
  }
  ~__cpp2rust_node_handle() {
    if (__node_ != nullptr) {
      std::__cpp2rust_delete(*__allocator_, __node_);
    }
    delete __allocator_;
  }
  allocator_type get_allocator() const { return *__allocator_; }

  bool empty() const noexcept { return __node_ == nullptr; }
  explicit operator bool() const noexcept { return __node_ != nullptr; }
  Value &value() const { return __node_->value; }
  template <class V = Value>
  typename remove_const<typename V::first_type>::type &key() const {
    return const_cast<typename remove_const<typename V::first_type>::type &>(
        __node_->value.first);
  }
  template <class V = Value> typename V::second_type &mapped() const {
    return __node_->value.second;
  }
  void swap(__cpp2rust_node_handle &other) noexcept {
    Node *node = __node_;
    __node_ = other.__node_;
    other.__node_ = node;
    Alloc *allocator = __allocator_;
    __allocator_ = other.__allocator_;
    other.__allocator_ = allocator;
  }

  Node *__release() noexcept {
    Node *node = __node_;
    __node_ = nullptr;
    return node;
  }

  Node *__node_;
  // Null if there is no node.
  Alloc *__allocator_;
};

template <class Iterator, class NodeType> struct __cpp2rust_insert_return {
  Iterator position;
  bool inserted;
  NodeType node;
};

template <class C> bool __cpp2rust_equal(const C &a, const C &b) {
  auto i = a.begin();
  auto j = b.begin();
  while (i != a.end() && j != b.end()) {
    if (!(*i == *j)) {
      return false;
    }
    ++i;
    ++j;
  }
  return i == a.end() && j == b.end();
}

template <class C> bool __cpp2rust_less(const C &a, const C &b) {
  auto i = a.begin();
  auto j = b.begin();
  while (i != a.end() && j != b.end()) {
    if (*i < *j) {
      return true;
    }
    if (*j < *i) {
      return false;
    }
    ++i;
    ++j;
  }
  return i == a.end() && j != b.end();
}

#if __cplusplus >= 202002L
template <class T>
  requires requires(const T &a) { a < a; }
constexpr auto __cpp2rust_three_way(const T &a, const T &b) {
  if constexpr (three_way_comparable<T>) {
    return a <=> b;
  } else {
    return a < b   ? weak_ordering::less
           : b < a ? weak_ordering::greater
                   : weak_ordering::equivalent;
  }
}

template <class T>
using __cpp2rust_order = decltype(std::__cpp2rust_three_way(
    declval<const T &>(), declval<const T &>()));

template <class C>
__cpp2rust_order<typename C::value_type> __cpp2rust_compare(const C &a,
                                                            const C &b) {
  typedef __cpp2rust_order<typename C::value_type> Result;
  auto i = a.begin();
  auto j = b.begin();
  while (i != a.end() && j != b.end()) {
    Result order = std::__cpp2rust_three_way(*i, *j);
    if (order != 0) {
      return order;
    }
    ++i;
    ++j;
  }
  return i != a.end()   ? Result(strong_ordering::greater)
         : j != b.end() ? Result(strong_ordering::less)
                        : Result(strong_ordering::equal);
}
#endif

template <class Container, class Pred>
size_t __cpp2rust_erase_nodes_if(Container &container, Pred &pred) {
  size_t old_size = container.size();
  for (auto position = container.begin(); position != container.end();) {
    if (pred(*position)) {
      position = container.erase(position);
    } else {
      ++position;
    }
  }
  return old_size - container.size();
}
} // namespace std

#define __CPP2RUST_COMPARE(Container, Params, Args)                            \
  template <Params>                                                            \
  bool operator==(const Container<Args> &a, const Container<Args> &b) {        \
    return a.size() == b.size() && std::__cpp2rust_equal(a, b);                \
  }                                                                            \
  __CPP2RUST_ORDER(Container, __CPP2RUST_LIST(Params), __CPP2RUST_LIST(Args))  \
  template <Params>                                                            \
  void swap(Container<Args> &a, Container<Args> &b) noexcept {                 \
    a.swap(b);                                                                 \
  }
#define __CPP2RUST_LIST(...) __VA_ARGS__
#if __cplusplus >= 202002L
#define __CPP2RUST_ORDER(Container, Params, Args)                              \
  template <Params>                                                            \
  __cpp2rust_order<typename Container<Args>::value_type> operator<=>(          \
      const Container<Args> &a, const Container<Args> &b) {                    \
    return std::__cpp2rust_compare(a, b);                                      \
  }
#else
#define __CPP2RUST_ORDER(Container, Params, Args)                              \
  template <Params>                                                            \
  bool operator!=(const Container<Args> &a, const Container<Args> &b) {        \
    return !(a == b);                                                          \
  }                                                                            \
  template <Params>                                                            \
  bool operator<(const Container<Args> &a, const Container<Args> &b) {         \
    return std::__cpp2rust_less(a, b);                                         \
  }                                                                            \
  template <Params>                                                            \
  bool operator>(const Container<Args> &a, const Container<Args> &b) {         \
    return std::__cpp2rust_less(b, a);                                         \
  }                                                                            \
  template <Params>                                                            \
  bool operator<=(const Container<Args> &a, const Container<Args> &b) {        \
    return !std::__cpp2rust_less(b, a);                                        \
  }                                                                            \
  template <Params>                                                            \
  bool operator>=(const Container<Args> &a, const Container<Args> &b) {        \
    return !std::__cpp2rust_less(a, b);                                        \
  }
#endif

#endif
