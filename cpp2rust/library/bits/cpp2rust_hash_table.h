// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The hash table of the unordered containers. Its nodes are in the order that
// they have in libstdc++, as programs may depend on it.
#ifndef CPP2RUST_LIBRARY_HASH_TABLE_H
#define CPP2RUST_LIBRARY_HASH_TABLE_H

#include <bits/cpp2rust_container.h>
#include <bits/functional_hash.h>
#include <cstdlib>

// Not a system header, even if one includes it.
# 16 "bits/cpp2rust_hash_table.h"
namespace std {
struct __cpp2rust_hash_link {
  __cpp2rust_hash_link *next;

  __cpp2rust_hash_link() : next(nullptr) {}
};

template <class Value> struct __cpp2rust_hash_node : __cpp2rust_hash_link {
  typedef __cpp2rust_hash_link __cpp2rust_links;

  size_t code;
  Value value;

  template <class... Args>
  explicit __cpp2rust_hash_node(Args &&...args)
      : code(0), value(std::forward<Args>(args)...) {}
  template <class K, class... Args>
  __cpp2rust_hash_node(__cpp2rust_mapped, K &&key, Args &&...args)
      : code(0),
        value(std::__cpp2rust_pair_in_place<typename Value::first_type,
                                            typename Value::second_type>(
            typename Value::first_type(std::forward<K>(key)),
            typename Value::second_type(std::forward<Args>(args)...))) {}
  template <class Alloc, class... Args>
  __cpp2rust_hash_node(allocator_arg_t, const Alloc &allocator, Args &&...args)
      : code(0), value(__cpp2rust_using_allocator<Value>::make(
                     allocator, std::forward<Args>(args)...)) {}
};

// The first size of a table that is not less than n.
inline size_t __cpp2rust_next_bucket_count(size_t n) {
  static const unsigned small[] = {1, 2,  2,  3,  5,  5,  7,
                                   7, 11, 11, 11, 11, 13, 13};
  static const unsigned primes[] = {
      17,         19,         23,         29,         31,         37,
      41,         43,         47,         53,         59,         61,
      67,         71,         73,         79,         83,         89,
      97,         103,        109,        113,        127,        137,
      139,        149,        157,        167,        179,        193,
      199,        211,        227,        241,        257,        277,
      293,        313,        337,        359,        383,        409,
      439,        467,        503,        541,        577,        619,
      661,        709,        761,        823,        887,        953,
      1031,       1109,       1193,       1289,       1381,       1493,
      1613,       1741,       1879,       2029,       2179,       2357,
      2549,       2753,       2971,       3209,       3469,       3739,
      4027,       4349,       4703,       5087,       5503,       5953,
      6427,       6949,       7517,       8123,       8783,       9497,
      10273,      11113,      12011,      12983,      14033,      15173,
      16411,      17749,      19183,      20753,      22447,      24281,
      26267,      28411,      30727,      33223,      35933,      38873,
      42043,      45481,      49201,      53201,      57557,      62233,
      67307,      72817,      78779,      85229,      92203,      99733,
      107897,     116731,     126271,     136607,     147793,     159871,
      172933,     187091,     202409,     218971,     236897,     256279,
      277261,     299951,     324503,     351061,     379787,     410857,
      444487,     480881,     520241,     562841,     608903,     658753,
      712697,     771049,     834181,     902483,     976369,     1056323,
      1142821,    1236397,    1337629,    1447153,    1565659,    1693859,
      1832561,    1982627,    2144977,    2320627,    2510653,    2716249,
      2938679,    3179303,    3439651,    3721303,    4026031,    4355707,
      4712381,    5098259,    5515729,    5967347,    6456007,    6984629,
      7556579,    8175383,    8844859,    9569143,    10352717,   11200489,
      12117689,   13109983,   14183539,   15345007,   16601593,   17961079,
      19431899,   21023161,   22744717,   24607243,   26622317,   28802401,
      31160981,   33712729,   36473443,   39460231,   42691603,   46187573,
      49969847,   54061849,   58488943,   63278561,   68460391,   74066549,
      80131819,   86693767,   93793069,   101473717,  109783337,  118773397,
      128499677,  139022417,  150406843,  162723577,  176048909,  190465427,
      206062531,  222936881,  241193053,  260944219,  282312799,  305431229,
      330442829,  357502601,  386778277,  418451333,  452718089,  489790921,
      529899637,  573292817,  620239453,  671030513,  725980837,  785430967,
      849749479,  919334987,  994618837,  1076067617, 1164186217, 1259520799,
      1362662261, 1474249943, 1594975441, 1725587117, 1866894511};
  if (n < 14) {
    return small[n];
  }
  size_t count = sizeof(primes) / sizeof(primes[0]);
  size_t first = 0;
  while (count > 0) {
    size_t half = count / 2;
    if (primes[first + half] < n) {
      first += half + 1;
      count -= half + 1;
    } else {
      count = half;
    }
  }
  return first < sizeof(primes) / sizeof(primes[0]) ? primes[first] : n | 1;
}

template <class Value, bool Const> class __cpp2rust_hash_iterator {
public:
  typedef forward_iterator_tag iterator_category;
  typedef Value value_type;
  typedef ptrdiff_t difference_type;
  typedef typename conditional<Const, const Value *, Value *>::type pointer;
  typedef typename conditional<Const, const Value &, Value &>::type reference;

  __cpp2rust_hash_iterator() noexcept : __link_(nullptr) {}
  explicit __cpp2rust_hash_iterator(__cpp2rust_hash_link *link) noexcept
      : __link_(link) {}
  template <bool C, typename enable_if<Const && !C, int>::type = 0>
  __cpp2rust_hash_iterator(
      const __cpp2rust_hash_iterator<Value, C> &other) noexcept
      : __link_(other.__link_) {}

  reference operator*() const {
    return static_cast<__cpp2rust_hash_node<Value> *>(__link_)->value;
  }
  pointer operator->() const {
    return &static_cast<__cpp2rust_hash_node<Value> *>(__link_)->value;
  }
  __cpp2rust_hash_iterator &operator++() {
    __link_ = __link_->next;
    return *this;
  }
  __cpp2rust_hash_iterator operator++(int) {
    __cpp2rust_hash_iterator old = *this;
    __link_ = __link_->next;
    return old;
  }

  __cpp2rust_hash_link *__link_;
};

template <class Value, bool C, bool D>
bool operator==(const __cpp2rust_hash_iterator<Value, C> &a,
                const __cpp2rust_hash_iterator<Value, D> &b) noexcept {
  return a.__link_ == b.__link_;
}
#if __cplusplus < 202002L
template <class Value, bool C, bool D>
bool operator!=(const __cpp2rust_hash_iterator<Value, C> &a,
                const __cpp2rust_hash_iterator<Value, D> &b) noexcept {
  return a.__link_ != b.__link_;
}
#endif

// Iterates over the nodes of a bucket.
template <class Value, bool Const>
class __cpp2rust_hash_local_iterator
    : public __cpp2rust_hash_iterator<Value, Const> {
  typedef __cpp2rust_hash_iterator<Value, Const> Base;

public:
  __cpp2rust_hash_local_iterator() noexcept
      : Base(), __bucket_(0), __bucket_count_(0) {}
  __cpp2rust_hash_local_iterator(__cpp2rust_hash_link *link, size_t bucket,
                                 size_t bucket_count) noexcept
      : Base(link), __bucket_(bucket), __bucket_count_(bucket_count) {}
  template <bool C, typename enable_if<Const && !C, int>::type = 0>
  __cpp2rust_hash_local_iterator(
      const __cpp2rust_hash_local_iterator<Value, C> &other) noexcept
      : Base(other), __bucket_(other.__bucket_),
        __bucket_count_(other.__bucket_count_) {}

  __cpp2rust_hash_local_iterator &operator++() {
    __cpp2rust_hash_link *next = this->__link_->next;
    if (next != nullptr &&
        static_cast<__cpp2rust_hash_node<Value> *>(next)->code %
                __bucket_count_ !=
            __bucket_) {
      next = nullptr;
    }
    this->__link_ = next;
    return *this;
  }
  __cpp2rust_hash_local_iterator operator++(int) {
    __cpp2rust_hash_local_iterator old = *this;
    ++*this;
    return old;
  }

  size_t __bucket_;
  size_t __bucket_count_;
};

template <class Key, class Value, class KeyOf, class Hash, class Equal,
          class Alloc, bool Unique>
class __cpp2rust_hash_table {
  typedef __cpp2rust_hash_link Link;
  typedef __cpp2rust_hash_node<Value> Node;

public:
  typedef Key key_type;
  typedef Value value_type;
  typedef Hash hasher;
  typedef Equal key_equal;
  typedef Alloc allocator_type;
  typedef size_t size_type;
  typedef ptrdiff_t difference_type;
  typedef Value &reference;
  typedef const Value &const_reference;
  typedef Value *pointer;
  typedef const Value *const_pointer;
  typedef __cpp2rust_hash_iterator<Value, is_same<Key, Value>::value> iterator;
  typedef __cpp2rust_hash_iterator<Value, true> const_iterator;
  typedef __cpp2rust_hash_local_iterator<Value, is_same<Key, Value>::value>
      local_iterator;
  typedef __cpp2rust_hash_local_iterator<Value, true> const_local_iterator;
  typedef __cpp2rust_node_handle<Node, Value, Alloc> node_type;
  typedef __cpp2rust_insert_return<iterator, node_type> insert_return_type;
  typedef typename conditional<Unique, pair<iterator, bool>, iterator>::type
      __insert_result;

  explicit __cpp2rust_hash_table(size_type buckets = 0,
                                 const Hash &hash = Hash(),
                                 const Equal &equal = Equal(),
                                 const Alloc &allocator = Alloc())
      : head_(new Link()), buckets_(nullptr), bucket_count_(0), size_(0),
        max_load_factor_(1.0f), next_resize_(0), hash_(hash), equal_(equal),
        allocator_(allocator) {
    __reset(1);
    __reset(__next_bucket_count(buckets));
  }
  explicit __cpp2rust_hash_table(const Alloc &allocator)
      : __cpp2rust_hash_table(0, Hash(), Equal(), allocator) {}
  __cpp2rust_hash_table(size_type buckets, const Alloc &allocator)
      : __cpp2rust_hash_table(buckets, Hash(), Equal(), allocator) {}
  __cpp2rust_hash_table(size_type buckets, const Hash &hash,
                        const Alloc &allocator)
      : __cpp2rust_hash_table(buckets, hash, Equal(), allocator) {}
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  __cpp2rust_hash_table(It first, It last, size_type buckets = 0,
                        const Hash &hash = Hash(), const Equal &equal = Equal(),
                        const Alloc &allocator = Alloc())
      : head_(new Link()), buckets_(nullptr), bucket_count_(0), size_(0),
        max_load_factor_(1.0f), next_resize_(0), hash_(hash), equal_(equal),
        allocator_(allocator) {
    __reset(1);
    __insert_all(first, last, buckets);
  }
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  __cpp2rust_hash_table(It first, It last, const Alloc &allocator)
      : __cpp2rust_hash_table(first, last, 0, Hash(), Equal(), allocator) {}
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  __cpp2rust_hash_table(It first, It last, size_type buckets,
                        const Alloc &allocator)
      : __cpp2rust_hash_table(first, last, buckets, Hash(), Equal(),
                              allocator) {}
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  __cpp2rust_hash_table(It first, It last, size_type buckets, const Hash &hash,
                        const Alloc &allocator)
      : __cpp2rust_hash_table(first, last, buckets, hash, Equal(), allocator) {}
  __cpp2rust_hash_table(initializer_list<Value> values, size_type buckets = 0,
                        const Hash &hash = Hash(), const Equal &equal = Equal(),
                        const Alloc &allocator = Alloc())
      : head_(new Link()), buckets_(nullptr), bucket_count_(0), size_(0),
        max_load_factor_(1.0f), next_resize_(0), hash_(hash), equal_(equal),
        allocator_(allocator) {
    __reset(1);
    __insert_all(values.begin(), values.end(), buckets);
  }
  __cpp2rust_hash_table(initializer_list<Value> values, const Alloc &allocator)
      : __cpp2rust_hash_table(values, 0, Hash(), Equal(), allocator) {}
  __cpp2rust_hash_table(initializer_list<Value> values, size_type buckets,
                        const Alloc &allocator)
      : __cpp2rust_hash_table(values, buckets, Hash(), Equal(), allocator) {}
  __cpp2rust_hash_table(initializer_list<Value> values, size_type buckets,
                        const Hash &hash, const Alloc &allocator)
      : __cpp2rust_hash_table(values, buckets, hash, Equal(), allocator) {}
  __cpp2rust_hash_table(const __cpp2rust_hash_table &other)
      : head_(new Link()), buckets_(nullptr), bucket_count_(0), size_(0),
        max_load_factor_(1.0f), next_resize_(0), hash_(other.hash_),
        equal_(other.equal_),
        allocator_(std::__cpp2rust_copied(other.allocator_)) {
    __copy_from(other);
  }
  __cpp2rust_hash_table(const __cpp2rust_hash_table &other,
                        const __type_identity_t<Alloc> &allocator)
      : head_(new Link()), buckets_(nullptr), bucket_count_(0), size_(0),
        max_load_factor_(1.0f), next_resize_(0), hash_(other.hash_),
        equal_(other.equal_), allocator_(allocator) {
    __copy_from(other);
  }
  __cpp2rust_hash_table(__cpp2rust_hash_table &&other)
      : head_(other.head_), buckets_(other.buckets_),
        bucket_count_(other.bucket_count_), size_(other.size_),
        max_load_factor_(other.max_load_factor_),
        next_resize_(other.next_resize_), hash_(other.hash_),
        equal_(other.equal_), allocator_(std::move(other.allocator_)) {
    other.head_ = new Link();
    other.buckets_ = nullptr;
    other.size_ = 0;
    other.next_resize_ = 0;
    other.__reset(1);
  }
  __cpp2rust_hash_table(__cpp2rust_hash_table &&other,
                        const __type_identity_t<Alloc> &allocator)
      : head_(new Link()), buckets_(nullptr), bucket_count_(0), size_(0),
        max_load_factor_(1.0f), next_resize_(0), hash_(other.hash_),
        equal_(other.equal_), allocator_(allocator) {
    __reset(1);
    __take(other);
  }
  ~__cpp2rust_hash_table() {
    __destroy();
    delete[] buckets_;
    delete head_;
  }

  __cpp2rust_hash_table &operator=(const __cpp2rust_hash_table &other) {
    if (this != &other) {
      __destroy();
      hash_ = other.hash_;
      equal_ = other.equal_;
      std::__cpp2rust_copy_allocator(allocator_, other.allocator_);
      __copy_from(other);
    }
    return *this;
  }
  __cpp2rust_hash_table &operator=(__cpp2rust_hash_table &&other) {
    if (this != &other) {
      clear();
      if (std::__cpp2rust_takes_memory(allocator_, other.allocator_)) {
        std::__cpp2rust_move_allocator(allocator_, other.allocator_);
        __swap(other);
        other.next_resize_ = 0;
        other.__reset(1);
      } else {
        __take(other);
      }
    }
    return *this;
  }
  __cpp2rust_hash_table &operator=(initializer_list<Value> values) {
    clear();
    if (bucket_count_ < __buckets_for(values.size())) {
      rehash(__buckets_for(values.size()));
    }
    insert(values.begin(), values.end());
    return *this;
  }

  iterator begin() noexcept { return iterator(head_->next); }
  const_iterator begin() const noexcept { return const_iterator(head_->next); }
  const_iterator cbegin() const noexcept { return const_iterator(head_->next); }
  iterator end() noexcept { return iterator(nullptr); }
  const_iterator end() const noexcept { return const_iterator(nullptr); }
  const_iterator cend() const noexcept { return const_iterator(nullptr); }

  local_iterator begin(size_type bucket) {
    return local_iterator(__first_in(bucket), bucket, bucket_count_);
  }
  const_local_iterator begin(size_type bucket) const {
    return const_local_iterator(__first_in(bucket), bucket, bucket_count_);
  }
  const_local_iterator cbegin(size_type bucket) const {
    return const_local_iterator(__first_in(bucket), bucket, bucket_count_);
  }
  local_iterator end(size_type) { return local_iterator(); }
  const_local_iterator end(size_type) const { return const_local_iterator(); }
  const_local_iterator cend(size_type) const { return const_local_iterator(); }

  bool empty() const noexcept { return size_ == 0; }
  size_type size() const noexcept { return size_; }
  size_type max_size() const noexcept {
    return static_cast<size_type>(-1) / 2 / sizeof(Node);
  }
  hasher hash_function() const { return hash_; }
  key_equal key_eq() const { return equal_; }
  allocator_type get_allocator() const noexcept { return allocator_; }

  void clear() noexcept {
    __destroy();
    __reset(bucket_count_);
  }
  void swap(__cpp2rust_hash_table &other) noexcept {
    __swap(other);
    std::__cpp2rust_swap_allocators(allocator_, other.allocator_);
  }

  __insert_result insert(const Value &value) {
    if constexpr (Unique) {
      size_t code = hash_(KeyOf::key(value));
      if (Node *node = __find(KeyOf::key(value), code)) {
        return pair<iterator, bool>(iterator(node), false);
      }
      return pair<iterator, bool>(__attach(__new(value), code), true);
    } else {
      return __insert_node(__new(value));
    }
  }
  __insert_result insert(Value &&value) {
    if constexpr (Unique) {
      size_t code = hash_(KeyOf::key(value));
      if (Node *node = __find(KeyOf::key(value), code)) {
        return pair<iterator, bool>(iterator(node), false);
      }
      return pair<iterator, bool>(__attach(__new(std::move(value)), code),
                                  true);
    } else {
      return __insert_node(__new(std::move(value)));
    }
  }
  template <class P,
            typename enable_if<!is_same<Key, Value>::value &&
                                   is_constructible<Value, P &&>::value,
                               int>::type = 0>
  __insert_result insert(P &&value) {
    return __insert_node(__new(std::forward<P>(value)));
  }
  iterator insert(const_iterator hint, const Value &value) {
    if constexpr (Unique) {
      return insert(value).first;
    } else {
      return __insert_hint(hint, __new(value));
    }
  }
  iterator insert(const_iterator hint, Value &&value) {
    if constexpr (Unique) {
      return insert(std::move(value)).first;
    } else {
      return __insert_hint(hint, __new(std::move(value)));
    }
  }
  template <class P,
            typename enable_if<!is_same<Key, Value>::value &&
                                   is_constructible<Value, P &&>::value,
                               int>::type = 0>
  iterator insert(const_iterator hint, P &&value) {
    return __insert_hint(hint, __new(std::forward<P>(value)));
  }
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  void insert(It first, It last) {
    if constexpr (!Unique) {
      __grow(__distance(first, last));
    }
    while (first != last) {
      insert(*first);
      ++first;
    }
  }
  void insert(initializer_list<Value> values) {
    insert(values.begin(), values.end());
  }
  template <class... Args> __insert_result emplace(Args &&...args) {
    return __insert_node(__new(std::forward<Args>(args)...));
  }
  template <class... Args>
  iterator emplace_hint(const_iterator hint, Args &&...args) {
    return __insert_hint(hint, __new(std::forward<Args>(args)...));
  }

  iterator erase(const_iterator position) {
    Link *next = position.__link_->next;
    __delete(__detach(position.__link_));
    return iterator(next);
  }
  iterator erase(const_iterator first, const_iterator last) {
    while (first != last) {
      first = erase(first);
    }
    return iterator(last.__link_);
  }
  size_type erase(const Key &key) {
    size_type old_size = size_;
    pair<iterator, iterator> range = equal_range(key);
    erase(range.first, range.second);
    return old_size - size_;
  }

  node_type extract(const_iterator position) {
    return node_type(__detach(position.__link_), allocator_);
  }
  node_type extract(const Key &key) {
    iterator position = find(key);
    if (position == end()) {
      return node_type();
    }
    return node_type(__detach(position.__link_), allocator_);
  }
  typename conditional<Unique, insert_return_type, iterator>::type
  insert(node_type &&node) {
    if constexpr (Unique) {
      if (node.empty()) {
        return insert_return_type{end(), false, node_type()};
      }
      size_t code = hash_(KeyOf::key(node.value()));
      if (Node *found = __find(KeyOf::key(node.value()), code)) {
        return insert_return_type{iterator(found), false, std::move(node)};
      }
      return insert_return_type{__attach(node.__release(), code), true,
                                node_type()};
    } else {
      if (node.empty()) {
        return end();
      }
      return __insert_node(node.__release());
    }
  }
  iterator insert(const_iterator hint, node_type &&node) {
    if constexpr (Unique) {
      return insert(std::move(node)).position;
    } else {
      return node.empty() ? end() : __insert_hint(hint, node.__release());
    }
  }
  template <class H, class E, bool U>
  void merge(__cpp2rust_hash_table<Key, Value, KeyOf, H, E, Alloc, U> &source) {
    Link *link = source.begin().__link_;
    while (link != nullptr) {
      Link *next = link->next;
      const Key &key = KeyOf::key(static_cast<Node *>(link)->value);
      if (!Unique || find(key) == end()) {
        __insert_node(source.__detach(link));
      }
      link = next;
    }
  }
  template <class H, class E, bool U>
  void
  merge(__cpp2rust_hash_table<Key, Value, KeyOf, H, E, Alloc, U> &&source) {
    merge(source);
  }

  iterator find(const Key &key) { return iterator(__find(key, hash_(key))); }
  const_iterator find(const Key &key) const {
    return const_iterator(__find(key, hash_(key)));
  }
  bool contains(const Key &key) const {
    return __find(key, hash_(key)) != nullptr;
  }
  size_type count(const Key &key) const { return __count(key); }
  pair<iterator, iterator> equal_range(const Key &key) {
    Link *first = __find(key, hash_(key));
    return pair<iterator, iterator>(iterator(first),
                                    iterator(__after_equal(key, first)));
  }
  pair<const_iterator, const_iterator> equal_range(const Key &key) const {
    Link *first = __find(key, hash_(key));
    return pair<const_iterator, const_iterator>(
        const_iterator(first), const_iterator(__after_equal(key, first)));
  }

#if __cplusplus >= 202002L
  // With a transparent hash function and comparison, keys of other types.
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent>
  iterator find(const K &key) {
    return iterator(__find(key, hash_(key)));
  }
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent>
  const_iterator find(const K &key) const {
    return const_iterator(__find(key, hash_(key)));
  }
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent>
  bool contains(const K &key) const {
    return __find(key, hash_(key)) != nullptr;
  }
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent>
  size_type count(const K &key) const {
    return __count(key);
  }
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent>
  pair<iterator, iterator> equal_range(const K &key) {
    Link *first = __find(key, hash_(key));
    return pair<iterator, iterator>(iterator(first),
                                    iterator(__after_equal(key, first)));
  }
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent>
  pair<const_iterator, const_iterator> equal_range(const K &key) const {
    Link *first = __find(key, hash_(key));
    return pair<const_iterator, const_iterator>(
        const_iterator(first), const_iterator(__after_equal(key, first)));
  }
#endif

  size_type bucket_count() const noexcept { return bucket_count_; }
  size_type max_bucket_count() const noexcept { return max_size(); }
  size_type bucket(const Key &key) const { return hash_(key) % bucket_count_; }
#if __cplusplus > 202302L
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent>
  size_type bucket(const K &key) const {
    return hash_(key) % bucket_count_;
  }
#endif
#if __cplusplus >= 202302L
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent,
            enable_if_t<!is_convertible_v<K, iterator> &&
                            !is_convertible_v<K, const_iterator>,
                        int> = 0>
  size_type erase(K &&key) {
    pair<iterator, iterator> range = equal_range(key);
    size_type old_size = size_;
    erase(range.first, range.second);
    return old_size - size_;
  }
  template <class K, class H = Hash, class E = Equal,
            class = typename H::is_transparent,
            class = typename E::is_transparent,
            enable_if_t<!is_convertible_v<K, iterator> &&
                            !is_convertible_v<K, const_iterator>,
                        int> = 0>
  node_type extract(K &&key) {
    iterator position = find(key);
    return position == end()
               ? node_type()
               : node_type(__detach(position.__link_), allocator_);
  }
#endif
  size_type bucket_size(size_type bucket) const {
    if (buckets_[bucket] == nullptr) {
      return 0;
    }
    size_type count = 0;
    Link *link = buckets_[bucket]->next;
    while (link != nullptr && __bucket(link) == bucket) {
      ++count;
      link = link->next;
    }
    return count;
  }
  float load_factor() const noexcept {
    return static_cast<float>(size_) / static_cast<float>(bucket_count_);
  }
  float max_load_factor() const noexcept { return max_load_factor_; }
  void max_load_factor(float factor) {
    max_load_factor_ = factor;
    next_resize_ = 0;
  }
  void rehash(size_type count) {
    size_type needed = __buckets_for(size_ + 1);
    count = __next_bucket_count(count < needed ? needed : count);
    if (count != bucket_count_) {
      __rehash(count);
    }
  }
  void reserve(size_type size) { rehash(__buckets_for(size)); }

  static const Key &__key_of(const_iterator position) {
    return KeyOf::key(*position);
  }

  Node *__detach(Link *link) {
    size_type bucket = __bucket(link);
    Link *previous = buckets_[bucket];
    while (previous->next != link) {
      previous = previous->next;
    }
    Link *next = link->next;
    size_type next_bucket = next != nullptr ? __bucket(next) : bucket;
    if (next_bucket != bucket) {
      buckets_[next_bucket] = previous;
    }
    if (previous == buckets_[bucket] &&
        (next == nullptr || next_bucket != bucket)) {
      buckets_[bucket] = nullptr;
    }
    previous->next = next;
    link->next = nullptr;
    --size_;
    return static_cast<Node *>(link);
  }

protected:
  template <class... Args> Node *__new(Args &&...args) const {
    return std::__cpp2rust_new_node<Node>(allocator_,
                                          std::forward<Args>(args)...);
  }
  void __delete(Node *node) const { std::__cpp2rust_delete(allocator_, node); }
  void __swap(__cpp2rust_hash_table &other) noexcept {
    std::swap(head_, other.head_);
    std::swap(buckets_, other.buckets_);
    std::swap(bucket_count_, other.bucket_count_);
    std::swap(size_, other.size_);
    std::swap(max_load_factor_, other.max_load_factor_);
    std::swap(next_resize_, other.next_resize_);
    std::swap(hash_, other.hash_);
    std::swap(equal_, other.equal_);
  }
  template <class It> void __insert_all(It first, It last, size_type buckets) {
    if constexpr (!Unique) {
      size_type count = __distance(first, last);
      if (buckets < count) {
        buckets = count;
      }
    }
    __reset(__next_bucket_count(buckets));
    while (first != last) {
      insert(*first);
      ++first;
    }
  }
  // Moves the elements of a table whose allocator may be another.
  void __take(__cpp2rust_hash_table &other) {
    if (std::__cpp2rust_same_allocator(allocator_, other.allocator_)) {
      __swap(other);
    } else {
      for (iterator position = other.begin(); position != other.end();
           ++position) {
        __insert_node(__new(std::move(const_cast<Value &>(*position))));
      }
      other.clear();
    }
  }
  static const Key &__key(const Link *link) {
    return KeyOf::key(static_cast<const Node *>(link)->value);
  }
  Link *__first_in(size_type bucket) const {
    return buckets_[bucket] != nullptr ? buckets_[bucket]->next : nullptr;
  }
  size_type __bucket(const Link *link) const {
    return static_cast<const Node *>(link)->code % bucket_count_;
  }
  static iterator __position(pair<iterator, bool> result) {
    return result.first;
  }
  static iterator __position(iterator result) { return result; }

  template <class It> static size_type __distance(It first, It last) {
    if constexpr (is_convertible<
                      typename iterator_traits<It>::iterator_category,
                      forward_iterator_tag>::value) {
      size_type count = 0;
      while (first != last) {
        ++count;
        ++first;
      }
      return count;
    } else {
      return first != last ? 1 : 0;
    }
  }

  size_type __next_bucket_count(size_type n) {
    size_type count = std::__cpp2rust_next_bucket_count(n);
    if (n != 0) {
      next_resize_ =
          static_cast<size_type>(static_cast<double>(count) * max_load_factor_);
    }
    return count;
  }
  size_type __buckets_for(size_type size) const {
    double count =
        static_cast<double>(size) / static_cast<double>(max_load_factor_);
    size_type buckets = static_cast<size_type>(count);
    return static_cast<double>(buckets) < count ? buckets + 1 : buckets;
  }

  template <class K> size_type __count(const K &key) const {
    Link *link = __find(key, hash_(key));
    size_type count = 0;
    while (link != nullptr && equal_(key, __key(link))) {
      ++count;
      link = link->next;
    }
    return count;
  }

  template <class K> Node *__find(const K &key, size_t code) const {
    size_type bucket = code % bucket_count_;
    if (buckets_[bucket] == nullptr) {
      return nullptr;
    }
    Link *link = buckets_[bucket]->next;
    while (link != nullptr && __bucket(link) == bucket) {
      Node *node = static_cast<Node *>(link);
      if (node->code == code && equal_(key, __key(link))) {
        return node;
      }
      link = link->next;
    }
    return nullptr;
  }
  template <class K> Link *__after_equal(const K &key, Link *link) const {
    while (link != nullptr && equal_(key, __key(link))) {
      link = link->next;
    }
    return link;
  }

  // Makes room for n more nodes.
  void __grow(size_type n) {
    if (size_ + n <= next_resize_) {
      return;
    }
    size_type size = size_ + n;
    if (next_resize_ == 0 && size < 11) {
      size = 11;
    }
    double needed =
        static_cast<double>(size) / static_cast<double>(max_load_factor_);
    if (needed >= static_cast<double>(bucket_count_)) {
      size_type count = static_cast<size_type>(needed) + 1;
      if (count < bucket_count_ * 2) {
        count = bucket_count_ * 2;
      }
      __rehash(__next_bucket_count(count));
    } else {
      next_resize_ = static_cast<size_type>(static_cast<double>(bucket_count_) *
                                            max_load_factor_);
    }
  }

  iterator __attach(Node *node, size_t code, Link *hint = nullptr) {
    if constexpr (Unique) {
      __grow(1);
      node->code = code;
      __link_first(node, code % bucket_count_);
    } else {
      // Next to the nodes with an equal key, if any: after the first in a small
      // table with a slow hash, and before it in any other.
      bool after = !__is_fast_hash<Hash>::value && size_ <= 20;
      const Key &key = KeyOf::key(node->value);
      while (hint != nullptr && !equal_(key, __key(hint))) {
        hint = after ? hint->next : nullptr;
      }
      __grow(1);
      node->code = code;
      size_type bucket = code % bucket_count_;
      Link *previous = hint != nullptr ? hint : __before(key, code);
      if (previous == nullptr) {
        __link_first(node, bucket);
      } else {
        if (after && hint == nullptr) {
          previous = previous->next;
        }
        node->next = previous->next;
        previous->next = node;
        if (node->next != nullptr && __bucket(node->next) != bucket) {
          buckets_[__bucket(node->next)] = node;
        }
      }
    }
    ++size_;
    return iterator(node);
  }

  // The node before the first one with the key, if any.
  Link *__before(const Key &key, size_t code) const {
    size_type bucket = code % bucket_count_;
    Link *previous = buckets_[bucket];
    if (previous == nullptr) {
      return nullptr;
    }
    while (previous->next != nullptr && __bucket(previous->next) == bucket) {
      if (static_cast<Node *>(previous->next)->code == code &&
          equal_(key, __key(previous->next))) {
        return previous;
      }
      previous = previous->next;
    }
    return nullptr;
  }

  // Makes the node the first of its bucket.
  void __link_first(Link *link, size_type bucket) {
    if (buckets_[bucket] != nullptr) {
      link->next = buckets_[bucket]->next;
      buckets_[bucket]->next = link;
      return;
    }
    link->next = head_->next;
    head_->next = link;
    if (link->next != nullptr) {
      buckets_[__bucket(link->next)] = link;
    }
    buckets_[bucket] = head_;
  }

  __insert_result __insert_node(Node *node) {
    size_t code = hash_(KeyOf::key(node->value));
    if constexpr (Unique) {
      if (Node *found = __find(KeyOf::key(node->value), code)) {
        __delete(node);
        return pair<iterator, bool>(iterator(found), false);
      }
      return pair<iterator, bool>(__attach(node, code), true);
    } else {
      return __attach(node, code);
    }
  }

  iterator __insert_hint(const_iterator hint, Node *node) {
    if constexpr (Unique) {
      return __insert_node(node).first;
    } else {
      size_t code = hash_(KeyOf::key(node->value));
      return __attach(node, code, hint.__link_);
    }
  }

  void __rehash(size_type count) {
    Link *link = head_->next;
    head_->next = nullptr;
    __reset_buckets(count);
    Link *previous = nullptr;
    size_type previous_bucket = 0;
    while (link != nullptr) {
      Link *next = link->next;
      size_type bucket = __bucket(link);
      if (!Unique && previous != nullptr && previous_bucket == bucket) {
        // The order of the nodes with equal keys is kept.
        link->next = previous->next;
        previous->next = link;
        if (link->next != nullptr && __bucket(link->next) != bucket) {
          buckets_[__bucket(link->next)] = link;
        }
      } else {
        __link_first(link, bucket);
      }
      previous = link;
      previous_bucket = bucket;
      link = next;
    }
  }

  void __reset_buckets(size_type count) {
    if (count != bucket_count_ || buckets_ == nullptr) {
      delete[] buckets_;
      buckets_ = new Link *[count];
      bucket_count_ = count;
    }
    for (size_type i = 0; i < count; ++i) {
      buckets_[i] = nullptr;
    }
  }

  void __reset(size_type count) {
    head_->next = nullptr;
    size_ = 0;
    __reset_buckets(count);
  }

  void __destroy() {
    Link *link = head_->next;
    while (link != nullptr) {
      Link *next = link->next;
      __delete(static_cast<Node *>(link));
      link = next;
    }
    head_->next = nullptr;
  }

  void __copy_from(const __cpp2rust_hash_table &other) {
    __reset(other.bucket_count_);
    Link *last = head_;
    for (Link *link = other.head_->next; link != nullptr; link = link->next) {
      Node *node = __new(static_cast<Node *>(link)->value);
      node->code = static_cast<Node *>(link)->code;
      last->next = node;
      size_type bucket = __bucket(node);
      if (buckets_[bucket] == nullptr) {
        buckets_[bucket] = last;
      }
      last = node;
    }
    size_ = other.size_;
    max_load_factor_ = other.max_load_factor_;
    next_resize_ = other.next_resize_;
  }

  // Before the first node.
  Link *head_;
  // The node before the first one of each bucket, or null if it is empty.
  Link **buckets_;
  size_type bucket_count_;
  size_type size_;
  float max_load_factor_;
  // The size from which the table is checked to need more buckets.
  size_type next_resize_;
  Hash hash_;
  Equal equal_;
  Alloc allocator_;
};

// [unord.hash]: equal containers may have their elements in different orders.
template <class C> bool __cpp2rust_unordered_equal(const C &a, const C &b) {
  if (a.size() != b.size()) {
    return false;
  }
  for (auto i = a.begin(); i != a.end(); ++i) {
    size_t in_a = 0;
    for (auto j = a.begin(); j != a.end(); ++j) {
      if (*i == *j) {
        ++in_a;
      }
    }
    size_t in_b = 0;
    for (auto j = b.begin(); j != b.end(); ++j) {
      if (*i == *j) {
        ++in_b;
      }
    }
    if (in_a != in_b) {
      return false;
    }
  }
  return true;
}

template <class C>
bool __cpp2rust_unordered_unique_equal(const C &a, const C &b) {
  if (a.size() != b.size()) {
    return false;
  }
  for (auto i = a.begin(); i != a.end(); ++i) {
    auto j = b.find(a.__key_of(i));
    if (j == b.end() || !(*i == *j)) {
      return false;
    }
  }
  return true;
}
} // namespace std

#endif
