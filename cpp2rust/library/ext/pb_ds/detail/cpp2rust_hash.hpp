// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The hash tables of __gnu_pbds, which are those of the standard library: the
// policies have no effect.
#ifndef CPP2RUST_LIBRARY_PB_DS_HASH
#define CPP2RUST_LIBRARY_PB_DS_HASH

#include <ext/pb_ds/detail/cpp2rust_tags.hpp>
#include <unordered_map>
#include <unordered_set>

// Not a system header, even if one includes it.
# 16 "hash_policy.hpp"
namespace __gnu_pbds {
struct null_hash_fn {};
struct null_probe_fn {};
template <class Size = std::size_t> struct linear_probe_fn {};
template <class Size = std::size_t> struct quadratic_probe_fn {};
template <class Size = std::size_t> struct direct_mask_range_hashing {};
template <class Size = std::size_t> struct direct_mod_range_hashing {};
template <class Size = std::size_t> struct hash_exponential_size_policy {};
struct hash_prime_size_policy {};
template <bool External = false, class Size = std::size_t>
struct hash_load_check_resize_trigger {};
template <bool External = false, class Size = std::size_t>
struct cc_hash_max_collision_check_resize_trigger {};
template <class SizePolicy = hash_exponential_size_policy<>,
          class Trigger = hash_load_check_resize_trigger<>,
          bool External = false, class Size = std::size_t>
struct hash_standard_resize_policy {};

namespace detail {
template <class Key, class Mapped, class Hash, class Equal>
struct __table_type {
  typedef std::unordered_map<Key, Mapped, Hash, Equal> type;
};
template <class Key, class Hash, class Equal>
struct __table_type<Key, null_type, Hash, Equal> {
  typedef std::unordered_set<Key, Hash, Equal> type;
};

template <class Key, class Mapped, class Hash, class Equal> class __hash_table {
  typedef __entry<Key, Mapped> Entry;
  typedef typename __table_type<Key, Mapped, Hash, Equal>::type Table;

public:
  typedef Hash hash_fn;
  typedef Equal eq_fn;
  typedef Key key_type;
  typedef const Key &key_const_reference;
  typedef Mapped mapped_type;
  typedef typename Entry::value_type value_type;
  typedef value_type &reference;
  typedef const value_type &const_reference;
  typedef std::size_t size_type;
  typedef std::ptrdiff_t difference_type;
  typedef typename Table::iterator iterator;
  typedef typename Table::const_iterator const_iterator;
  typedef iterator point_iterator;
  typedef const_iterator point_const_iterator;

  __hash_table() {}
  explicit __hash_table(const Hash &hash, const Equal &equal = Equal())
      : table_(0, hash, equal) {}
  template <class It> __hash_table(It first, It last) : table_(first, last) {}

  template <class It> void copy_from_range(It first, It last) {
    table_.insert(first, last);
  }

  bool empty() const { return table_.empty(); }
  size_type size() const { return table_.size(); }
  size_type max_size() const { return table_.max_size(); }
  void resize(size_type size) { table_.reserve(size); }

  iterator begin() { return table_.begin(); }
  const_iterator begin() const { return table_.begin(); }
  iterator end() { return table_.end(); }
  const_iterator end() const { return table_.end(); }

  point_iterator find(const Key &key) { return table_.find(key); }
  point_const_iterator find(const Key &key) const { return table_.find(key); }
  point_const_iterator find_end() const { return table_.end(); }

  std::pair<point_iterator, bool> insert(const_reference value) {
    return table_.insert(value);
  }
  typename Entry::__mapped_reference operator[](const Key &key) {
    return Entry::__mapped(*table_.insert(Entry::__make(key)).first);
  }
  bool erase(const Key &key) { return table_.erase(key) != 0; }
  template <class Predicate> size_type erase_if(Predicate predicate) {
    size_type erased = 0;
    for (auto it = table_.begin(); it != table_.end();) {
      if (predicate(*it)) {
        it = table_.erase(it);
        ++erased;
      } else {
        ++it;
      }
    }
    return erased;
  }
  void clear() { table_.clear(); }

protected:
  void __swap(__hash_table &other) { table_.swap(other.table_); }

private:
  Table table_;
};
} // namespace detail

template <class Key, class Mapped, class Hash = std::hash<Key>,
          class Equal = std::equal_to<Key>,
          class CombProbe = direct_mask_range_hashing<>,
          class Probe = linear_probe_fn<>,
          class Resize = hash_standard_resize_policy<>, bool StoreHash = false,
          class Allocator = std::allocator<char>>
class gp_hash_table : public detail::__hash_table<Key, Mapped, Hash, Equal> {
public:
  typedef gp_hash_tag container_category;
  using detail::__hash_table<Key, Mapped, Hash, Equal>::__hash_table;
  gp_hash_table() {}
  void swap(gp_hash_table &other) { this->__swap(other); }
};

template <class Key, class Mapped, class Hash = std::hash<Key>,
          class Equal = std::equal_to<Key>,
          class CombHash = direct_mask_range_hashing<>,
          class Resize = hash_standard_resize_policy<>, bool StoreHash = false,
          class Allocator = std::allocator<char>>
class cc_hash_table : public detail::__hash_table<Key, Mapped, Hash, Equal> {
public:
  typedef cc_hash_tag container_category;
  using detail::__hash_table<Key, Mapped, Hash, Equal>::__hash_table;
  cc_hash_table() {}
  void swap(cc_hash_table &other) { this->__swap(other); }
};
} // namespace __gnu_pbds
#endif
