// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The types that choose the data structures of __gnu_pbds.
#ifndef CPP2RUST_LIBRARY_PB_DS_TAGS
#define CPP2RUST_LIBRARY_PB_DS_TAGS

#include <cstddef>
#include <functional>
#include <type_traits>
#include <utility>

// Not a system header, even if one includes it.
# 16 "tag_and_trait.hpp"
namespace __gnu_pbds {
struct null_type {};
typedef null_type null_mapped_type;

struct container_tag {};
struct basic_branch_tag : container_tag {};
struct tree_tag : basic_branch_tag {};
struct rb_tree_tag : tree_tag {};
struct splay_tree_tag : tree_tag {};
struct ov_tree_tag : tree_tag {};
struct basic_hash_tag : container_tag {};
struct cc_hash_tag : basic_hash_tag {};
struct gp_hash_tag : basic_hash_tag {};
struct priority_queue_tag : container_tag {};
struct pairing_heap_tag : priority_queue_tag {};
struct binomial_heap_tag : priority_queue_tag {};
struct rc_binomial_heap_tag : priority_queue_tag {};
struct binary_heap_tag : priority_queue_tag {};
struct thin_heap_tag : priority_queue_tag {};

namespace detail {
// The elements of a map, or of a set if Mapped is null_type.
template <class Key, class Mapped> struct __entry {
  static constexpr bool __is_set = false;
  typedef std::pair<const Key, Mapped> value_type;
  typedef Mapped &__mapped_reference;
  static const Key &__key(const value_type &value) { return value.first; }
  static Mapped &__mapped(value_type &value) { return value.second; }
  static value_type __make(const Key &key) { return value_type(key, Mapped()); }
};
template <class Key> struct __entry<Key, null_type> {
  static constexpr bool __is_set = true;
  typedef Key value_type;
  typedef const Key &__mapped_reference;
  static const Key &__key(const value_type &value) { return value; }
  static const Key &__mapped(const value_type &value) { return value; }
  static const value_type &__make(const Key &key) { return key; }
};
} // namespace detail
} // namespace __gnu_pbds
#endif
