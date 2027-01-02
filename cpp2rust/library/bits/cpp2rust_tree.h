// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The red-black tree of the ordered containers.
#ifndef CPP2RUST_LIBRARY_TREE_H
#define CPP2RUST_LIBRARY_TREE_H

#include <bits/cpp2rust_container.h>

// Not a system header, even if one includes it.
# 13 "bits/cpp2rust_tree.h"
namespace std {
// The header of a tree is its end: `parent` is the root of the tree, `left` its
// first node, and `right` its last.
struct __cpp2rust_tree_link {
  __cpp2rust_tree_link *parent;
  __cpp2rust_tree_link *left;
  __cpp2rust_tree_link *right;
  bool red;

  __cpp2rust_tree_link()
      : parent(nullptr), left(nullptr), right(nullptr), red(true) {}
};

template <class Value> struct __cpp2rust_tree_node : __cpp2rust_tree_link {
  typedef __cpp2rust_tree_link __cpp2rust_links;

  Value value;

  template <class... Args>
  explicit __cpp2rust_tree_node(Args &&...args)
      : value(std::forward<Args>(args)...) {}
  template <class K, class... Args>
  __cpp2rust_tree_node(__cpp2rust_mapped, K &&key, Args &&...args)
      : value(std::__cpp2rust_pair_in_place<typename Value::first_type,
                                            typename Value::second_type>(
            typename Value::first_type(std::forward<K>(key)),
            typename Value::second_type(std::forward<Args>(args)...))) {}
  template <class Alloc, class... Args>
  __cpp2rust_tree_node(allocator_arg_t, const Alloc &allocator, Args &&...args)
      : value(__cpp2rust_using_allocator<Value>::make(
            allocator, std::forward<Args>(args)...)) {}
};

inline __cpp2rust_tree_link *__cpp2rust_tree_next(__cpp2rust_tree_link *link) {
  if (link->right != nullptr) {
    link = link->right;
    while (link->left != nullptr) {
      link = link->left;
    }
    return link;
  }
  __cpp2rust_tree_link *parent = link->parent;
  while (link == parent->right) {
    link = parent;
    parent = parent->parent;
  }
  // The header is the parent of the root, and may be its right too.
  return link->right != parent ? parent : link;
}

inline __cpp2rust_tree_link *
__cpp2rust_tree_previous(__cpp2rust_tree_link *link) {
  if (link->red && (link->parent == nullptr || link->parent->parent == link)) {
    return link->right;
  }
  if (link->left != nullptr) {
    link = link->left;
    while (link->right != nullptr) {
      link = link->right;
    }
    return link;
  }
  __cpp2rust_tree_link *parent = link->parent;
  while (link == parent->left) {
    link = parent;
    parent = parent->parent;
  }
  return parent;
}

// Puts `to`, which may be null, in the place of `from` in its parent.
inline void __cpp2rust_tree_replace(__cpp2rust_tree_link *header,
                                    __cpp2rust_tree_link *from,
                                    __cpp2rust_tree_link *to) {
  __cpp2rust_tree_link *parent = from->parent;
  if (parent == header) {
    header->parent = to;
  } else if (from == parent->left) {
    parent->left = to;
  } else {
    parent->right = to;
  }
  if (to != nullptr) {
    to->parent = parent;
  }
}

inline void __cpp2rust_tree_rotate_left(__cpp2rust_tree_link *header,
                                        __cpp2rust_tree_link *link) {
  __cpp2rust_tree_link *up = link->right;
  link->right = up->left;
  if (up->left != nullptr) {
    up->left->parent = link;
  }
  std::__cpp2rust_tree_replace(header, link, up);
  up->left = link;
  link->parent = up;
}

inline void __cpp2rust_tree_rotate_right(__cpp2rust_tree_link *header,
                                         __cpp2rust_tree_link *link) {
  __cpp2rust_tree_link *up = link->left;
  link->left = up->right;
  if (up->right != nullptr) {
    up->right->parent = link;
  }
  std::__cpp2rust_tree_replace(header, link, up);
  up->right = link;
  link->parent = up;
}

// Makes `link` a child of `parent`, which has none on that side.
inline void __cpp2rust_tree_insert(__cpp2rust_tree_link *header,
                                   __cpp2rust_tree_link *parent, bool left,
                                   __cpp2rust_tree_link *link) {
  link->parent = parent;
  link->left = nullptr;
  link->right = nullptr;
  link->red = true;
  if (parent == header) {
    header->parent = link;
    header->left = link;
    header->right = link;
  } else if (left) {
    parent->left = link;
    if (parent == header->left) {
      header->left = link;
    }
  } else {
    parent->right = link;
    if (parent == header->right) {
      header->right = link;
    }
  }

  while (link != header->parent && link->parent->red) {
    parent = link->parent;
    __cpp2rust_tree_link *grandparent = parent->parent;
    bool parent_left = parent == grandparent->left;
    __cpp2rust_tree_link *uncle =
        parent_left ? grandparent->right : grandparent->left;
    if (uncle != nullptr && uncle->red) {
      parent->red = false;
      uncle->red = false;
      grandparent->red = true;
      link = grandparent;
      continue;
    }
    if (parent_left) {
      if (link == parent->right) {
        std::__cpp2rust_tree_rotate_left(header, parent);
        link = parent;
        parent = link->parent;
      }
      parent->red = false;
      grandparent->red = true;
      std::__cpp2rust_tree_rotate_right(header, grandparent);
    } else {
      if (link == parent->left) {
        std::__cpp2rust_tree_rotate_right(header, parent);
        link = parent;
        parent = link->parent;
      }
      parent->red = false;
      grandparent->red = true;
      std::__cpp2rust_tree_rotate_left(header, grandparent);
    }
  }
  header->parent->red = false;
}

inline bool __cpp2rust_tree_is_black(const __cpp2rust_tree_link *link) {
  return link == nullptr || !link->red;
}

inline void __cpp2rust_tree_erase(__cpp2rust_tree_link *header,
                                  __cpp2rust_tree_link *link) {
  if (link == header->left) {
    header->left = header->left == header->right
                       ? header
                       : std::__cpp2rust_tree_next(link);
    if (header->left == header) {
      header->right = header;
    }
  } else if (link == header->right) {
    header->right = std::__cpp2rust_tree_previous(link);
  }

  // `child` takes the place of the node that leaves its place.
  __cpp2rust_tree_link *child;
  __cpp2rust_tree_link *parent;
  bool was_black;
  if (link->left == nullptr || link->right == nullptr) {
    child = link->left != nullptr ? link->left : link->right;
    parent = link->parent;
    was_black = !link->red;
    std::__cpp2rust_tree_replace(header, link, child);
  } else {
    __cpp2rust_tree_link *next = link->right;
    while (next->left != nullptr) {
      next = next->left;
    }
    child = next->right;
    was_black = !next->red;
    if (next->parent == link) {
      parent = next;
    } else {
      parent = next->parent;
      std::__cpp2rust_tree_replace(header, next, child);
      next->right = link->right;
      next->right->parent = next;
    }
    std::__cpp2rust_tree_replace(header, link, next);
    next->left = link->left;
    next->left->parent = next;
    next->red = link->red;
  }
  if (!was_black) {
    return;
  }

  while (child != header->parent && std::__cpp2rust_tree_is_black(child)) {
    if (child == parent->left) {
      __cpp2rust_tree_link *sibling = parent->right;
      if (sibling->red) {
        sibling->red = false;
        parent->red = true;
        std::__cpp2rust_tree_rotate_left(header, parent);
        sibling = parent->right;
      }
      if (std::__cpp2rust_tree_is_black(sibling->left) &&
          std::__cpp2rust_tree_is_black(sibling->right)) {
        sibling->red = true;
        child = parent;
        parent = parent->parent;
        continue;
      }
      if (std::__cpp2rust_tree_is_black(sibling->right)) {
        sibling->left->red = false;
        sibling->red = true;
        std::__cpp2rust_tree_rotate_right(header, sibling);
        sibling = parent->right;
      }
      sibling->red = parent->red;
      parent->red = false;
      sibling->right->red = false;
      std::__cpp2rust_tree_rotate_left(header, parent);
    } else {
      __cpp2rust_tree_link *sibling = parent->left;
      if (sibling->red) {
        sibling->red = false;
        parent->red = true;
        std::__cpp2rust_tree_rotate_right(header, parent);
        sibling = parent->left;
      }
      if (std::__cpp2rust_tree_is_black(sibling->left) &&
          std::__cpp2rust_tree_is_black(sibling->right)) {
        sibling->red = true;
        child = parent;
        parent = parent->parent;
        continue;
      }
      if (std::__cpp2rust_tree_is_black(sibling->left)) {
        sibling->right->red = false;
        sibling->red = true;
        std::__cpp2rust_tree_rotate_left(header, sibling);
        sibling = parent->left;
      }
      sibling->red = parent->red;
      parent->red = false;
      sibling->left->red = false;
      std::__cpp2rust_tree_rotate_right(header, parent);
    }
    break;
  }
  if (child != nullptr) {
    child->red = false;
  }
}

template <class Value, bool Const> class __cpp2rust_tree_iterator {
public:
  typedef bidirectional_iterator_tag iterator_category;
  typedef Value value_type;
  typedef ptrdiff_t difference_type;
  typedef typename conditional<Const, const Value *, Value *>::type pointer;
  typedef typename conditional<Const, const Value &, Value &>::type reference;

  __cpp2rust_tree_iterator() noexcept : __link_(nullptr) {}
  explicit __cpp2rust_tree_iterator(__cpp2rust_tree_link *link) noexcept
      : __link_(link) {}
  template <bool C, typename enable_if<Const && !C, int>::type = 0>
  __cpp2rust_tree_iterator(
      const __cpp2rust_tree_iterator<Value, C> &other) noexcept
      : __link_(other.__link_) {}

  reference operator*() const {
    return static_cast<__cpp2rust_tree_node<Value> *>(__link_)->value;
  }
  pointer operator->() const {
    return &static_cast<__cpp2rust_tree_node<Value> *>(__link_)->value;
  }
  __cpp2rust_tree_iterator &operator++() {
    __link_ = std::__cpp2rust_tree_next(__link_);
    return *this;
  }
  __cpp2rust_tree_iterator operator++(int) {
    __cpp2rust_tree_iterator old = *this;
    __link_ = std::__cpp2rust_tree_next(__link_);
    return old;
  }
  __cpp2rust_tree_iterator &operator--() {
    __link_ = std::__cpp2rust_tree_previous(__link_);
    return *this;
  }
  __cpp2rust_tree_iterator operator--(int) {
    __cpp2rust_tree_iterator old = *this;
    __link_ = std::__cpp2rust_tree_previous(__link_);
    return old;
  }

  __cpp2rust_tree_link *__link_;
};

template <class Value, bool C, bool D>
bool operator==(const __cpp2rust_tree_iterator<Value, C> &a,
                const __cpp2rust_tree_iterator<Value, D> &b) noexcept {
  return a.__link_ == b.__link_;
}
#if __cplusplus < 202002L
template <class Value, bool C, bool D>
bool operator!=(const __cpp2rust_tree_iterator<Value, C> &a,
                const __cpp2rust_tree_iterator<Value, D> &b) noexcept {
  return a.__link_ != b.__link_;
}
#endif

template <class Key, class Value, class KeyOf, class Compare, class Alloc,
          bool Unique>
class __cpp2rust_tree {
  typedef __cpp2rust_tree_link Link;
  typedef __cpp2rust_tree_node<Value> Node;

public:
  typedef Key key_type;
  typedef Value value_type;
  typedef Compare key_compare;
  typedef Alloc allocator_type;
  typedef size_t size_type;
  typedef ptrdiff_t difference_type;
  typedef Value &reference;
  typedef const Value &const_reference;
  typedef Value *pointer;
  typedef const Value *const_pointer;
  typedef __cpp2rust_tree_iterator<Value, is_same<Key, Value>::value> iterator;
  typedef __cpp2rust_tree_iterator<Value, true> const_iterator;
  typedef std::reverse_iterator<iterator> reverse_iterator;
  typedef std::reverse_iterator<const_iterator> const_reverse_iterator;
  typedef __cpp2rust_node_handle<Node, Value, Alloc> node_type;
  typedef __cpp2rust_insert_return<iterator, node_type> insert_return_type;
  typedef typename conditional<Unique, pair<iterator, bool>, iterator>::type
      __insert_result;

  __cpp2rust_tree() : header_(new Link()), size_(0), compare_(), allocator_() {
    __reset();
  }
  explicit __cpp2rust_tree(const Compare &compare,
                           const Alloc &allocator = Alloc())
      : header_(new Link()), size_(0), compare_(compare),
        allocator_(allocator) {
    __reset();
  }
  explicit __cpp2rust_tree(const Alloc &allocator)
      : header_(new Link()), size_(0), compare_(), allocator_(allocator) {
    __reset();
  }
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  __cpp2rust_tree(It first, It last)
      : header_(new Link()), size_(0), compare_(), allocator_() {
    __reset();
    insert(first, last);
  }
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  __cpp2rust_tree(It first, It last, const Compare &compare,
                  const Alloc &allocator = Alloc())
      : header_(new Link()), size_(0), compare_(compare),
        allocator_(allocator) {
    __reset();
    insert(first, last);
  }
  template <class It, __cpp2rust_enable_iterator<It> = 0>
  __cpp2rust_tree(It first, It last, const Alloc &allocator)
      : header_(new Link()), size_(0), compare_(), allocator_(allocator) {
    __reset();
    insert(first, last);
  }
  __cpp2rust_tree(initializer_list<Value> values)
      : header_(new Link()), size_(0), compare_(), allocator_() {
    __reset();
    insert(values.begin(), values.end());
  }
  __cpp2rust_tree(initializer_list<Value> values, const Compare &compare,
                  const Alloc &allocator = Alloc())
      : header_(new Link()), size_(0), compare_(compare),
        allocator_(allocator) {
    __reset();
    insert(values.begin(), values.end());
  }
  __cpp2rust_tree(initializer_list<Value> values, const Alloc &allocator)
      : header_(new Link()), size_(0), compare_(), allocator_(allocator) {
    __reset();
    insert(values.begin(), values.end());
  }
  __cpp2rust_tree(const __cpp2rust_tree &other)
      : header_(new Link()), size_(0), compare_(other.compare_),
        allocator_(std::__cpp2rust_copied(other.allocator_)) {
    __reset();
    __copy_from(other);
  }
  __cpp2rust_tree(const __cpp2rust_tree &other,
                  const __type_identity_t<Alloc> &allocator)
      : header_(new Link()), size_(0), compare_(other.compare_),
        allocator_(allocator) {
    __reset();
    __copy_from(other);
  }
  __cpp2rust_tree(__cpp2rust_tree &&other)
      : header_(other.header_), size_(other.size_), compare_(other.compare_),
        allocator_(std::move(other.allocator_)) {
    other.header_ = new Link();
    other.__reset();
  }
  __cpp2rust_tree(__cpp2rust_tree &&other,
                  const __type_identity_t<Alloc> &allocator)
      : header_(new Link()), size_(0), compare_(other.compare_),
        allocator_(allocator) {
    __reset();
    __take(other);
  }
  ~__cpp2rust_tree() {
    __destroy(header_->parent);
    delete header_;
  }

  __cpp2rust_tree &operator=(const __cpp2rust_tree &other) {
    if (this != &other) {
      clear();
      compare_ = other.compare_;
      std::__cpp2rust_copy_allocator(allocator_, other.allocator_);
      __copy_from(other);
    }
    return *this;
  }
  __cpp2rust_tree &operator=(__cpp2rust_tree &&other) {
    if (this != &other) {
      clear();
      if (std::__cpp2rust_takes_memory(allocator_, other.allocator_)) {
        std::__cpp2rust_move_allocator(allocator_, other.allocator_);
        std::swap(header_, other.header_);
        std::swap(size_, other.size_);
      } else {
        __take(other);
      }
      compare_ = std::move(other.compare_);
    }
    return *this;
  }
  __cpp2rust_tree &operator=(initializer_list<Value> values) {
    clear();
    insert(values.begin(), values.end());
    return *this;
  }

  iterator begin() noexcept { return iterator(header_->left); }
  const_iterator begin() const noexcept {
    return const_iterator(header_->left);
  }
  const_iterator cbegin() const noexcept {
    return const_iterator(header_->left);
  }
  iterator end() noexcept { return iterator(header_); }
  const_iterator end() const noexcept { return const_iterator(header_); }
  const_iterator cend() const noexcept { return const_iterator(header_); }
  reverse_iterator rbegin() noexcept { return reverse_iterator(end()); }
  const_reverse_iterator rbegin() const noexcept {
    return const_reverse_iterator(end());
  }
  const_reverse_iterator crbegin() const noexcept {
    return const_reverse_iterator(end());
  }
  reverse_iterator rend() noexcept { return reverse_iterator(begin()); }
  const_reverse_iterator rend() const noexcept {
    return const_reverse_iterator(begin());
  }
  const_reverse_iterator crend() const noexcept {
    return const_reverse_iterator(begin());
  }

  bool empty() const noexcept { return size_ == 0; }
  size_type size() const noexcept { return size_; }
  size_type max_size() const noexcept {
    return static_cast<size_type>(-1) / 2 / sizeof(Node);
  }
  Compare key_comp() const { return compare_; }
  allocator_type get_allocator() const noexcept { return allocator_; }

  void clear() noexcept {
    __destroy(header_->parent);
    __reset();
  }
  void swap(__cpp2rust_tree &other) noexcept {
    std::swap(header_, other.header_);
    std::swap(size_, other.size_);
    std::swap(compare_, other.compare_);
    std::__cpp2rust_swap_allocators(allocator_, other.allocator_);
  }

  __insert_result insert(const Value &value) {
    if constexpr (Unique) {
      Link *parent = __unique_parent(KeyOf::key(value));
      if (parent == nullptr) {
        return pair<iterator, bool>(lower_bound(KeyOf::key(value)), false);
      }
      return pair<iterator, bool>(__attach(parent, __new(value)), true);
    } else {
      return __insert_node(__new(value));
    }
  }
  __insert_result insert(Value &&value) {
    if constexpr (Unique) {
      Link *parent = __unique_parent(KeyOf::key(value));
      if (parent == nullptr) {
        return pair<iterator, bool>(lower_bound(KeyOf::key(value)), false);
      }
      return pair<iterator, bool>(__attach(parent, __new(std::move(value))),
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
    while (first != last) {
      if constexpr (is_same<typename remove_cv<typename remove_reference<
                                decltype(*first)>::type>::type,
                            Value>::value) {
        insert(end(), *first);
      } else {
        __insert_hint(end(), __new(*first));
      }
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
    Link *next = std::__cpp2rust_tree_next(position.__link_);
    __delete(__detach(position.__link_));
    return iterator(next);
  }
  iterator erase(const_iterator first, const_iterator last) {
    if (first == begin() && last == end()) {
      clear();
      return end();
    }
    while (first != last) {
      first = erase(first);
    }
    return iterator(last.__link_);
  }
  size_type erase(const Key &key) {
    pair<iterator, iterator> range = equal_range(key);
    size_type old_size = size_;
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
      Link *parent = __unique_parent(KeyOf::key(node.value()));
      if (parent == nullptr) {
        return insert_return_type{lower_bound(KeyOf::key(node.value())), false,
                                  std::move(node)};
      }
      return insert_return_type{__attach(parent, node.__release()), true,
                                node_type()};
    } else {
      if (node.empty()) {
        return end();
      }
      return __insert_node(node.__release());
    }
  }
  iterator insert(const_iterator hint, node_type &&node) {
    if (node.empty()) {
      return end();
    }
    if constexpr (Unique) {
      Link *parent = __unique_parent(KeyOf::key(node.value()));
      if (parent == nullptr) {
        return lower_bound(KeyOf::key(node.value()));
      }
      return __attach(parent, node.__release());
    } else {
      return __insert_hint(hint, node.__release());
    }
  }
  template <class C, bool U>
  void merge(__cpp2rust_tree<Key, Value, KeyOf, C, Alloc, U> &source) {
    typename __cpp2rust_tree<Key, Value, KeyOf, C, Alloc, U>::iterator
        position = source.begin();
    while (position != source.end()) {
      typename __cpp2rust_tree<Key, Value, KeyOf, C, Alloc, U>::iterator
          current = position;
      ++position;
      if constexpr (Unique) {
        Link *parent = __unique_parent(KeyOf::key(*current));
        if (parent != nullptr) {
          __attach(parent, source.__detach(current.__link_));
        }
      } else {
        __insert_node(source.__detach(current.__link_));
      }
    }
  }
  template <class C, bool U>
  void merge(__cpp2rust_tree<Key, Value, KeyOf, C, Alloc, U> &&source) {
    merge(source);
  }

  iterator find(const Key &key) { return iterator(__find(key)); }
  const_iterator find(const Key &key) const {
    return const_iterator(__find(key));
  }
  size_type count(const Key &key) const { return __count(key); }
  bool contains(const Key &key) const { return __find(key) != header_; }
  iterator lower_bound(const Key &key) { return iterator(__lower_bound(key)); }
  const_iterator lower_bound(const Key &key) const {
    return const_iterator(__lower_bound(key));
  }
  iterator upper_bound(const Key &key) { return iterator(__upper_bound(key)); }
  const_iterator upper_bound(const Key &key) const {
    return const_iterator(__upper_bound(key));
  }
  pair<iterator, iterator> equal_range(const Key &key) {
    return pair<iterator, iterator>(lower_bound(key), upper_bound(key));
  }
  pair<const_iterator, const_iterator> equal_range(const Key &key) const {
    return pair<const_iterator, const_iterator>(lower_bound(key),
                                                upper_bound(key));
  }

  // With a transparent comparison, keys of other types.
  template <class K, class C = Compare, class = typename C::is_transparent>
  iterator find(const K &key) {
    return iterator(__find(key));
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  const_iterator find(const K &key) const {
    return const_iterator(__find(key));
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  size_type count(const K &key) const {
    return __count(key);
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  bool contains(const K &key) const {
    return __find(key) != header_;
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  iterator lower_bound(const K &key) {
    return iterator(__lower_bound(key));
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  const_iterator lower_bound(const K &key) const {
    return const_iterator(__lower_bound(key));
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  iterator upper_bound(const K &key) {
    return iterator(__upper_bound(key));
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  const_iterator upper_bound(const K &key) const {
    return const_iterator(__upper_bound(key));
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  pair<iterator, iterator> equal_range(const K &key) {
    return pair<iterator, iterator>(iterator(__lower_bound(key)),
                                    iterator(__upper_bound(key)));
  }
  template <class K, class C = Compare, class = typename C::is_transparent>
  pair<const_iterator, const_iterator> equal_range(const K &key) const {
    return pair<const_iterator, const_iterator>(
        const_iterator(__lower_bound(key)), const_iterator(__upper_bound(key)));
  }

#if __cplusplus >= 202302L
  template <class K, class C = Compare, class = typename C::is_transparent,
            enable_if_t<!is_convertible_v<K, iterator> &&
                            !is_convertible_v<K, const_iterator>,
                        int> = 0>
  size_type erase(K &&key) {
    pair<iterator, iterator> range = equal_range(key);
    size_type old_size = size_;
    erase(range.first, range.second);
    return old_size - size_;
  }
  template <class K, class C = Compare, class = typename C::is_transparent,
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

  Node *__detach(Link *link) {
    std::__cpp2rust_tree_erase(header_, link);
    --size_;
    return static_cast<Node *>(link);
  }

protected:
  template <class... Args> Node *__new(Args &&...args) const {
    return std::__cpp2rust_new_node<Node>(allocator_,
                                          std::forward<Args>(args)...);
  }
  void __delete(Node *node) const { std::__cpp2rust_delete(allocator_, node); }
  // Moves the elements of a tree whose allocator may be another.
  void __take(__cpp2rust_tree &other) {
    if (std::__cpp2rust_same_allocator(allocator_, other.allocator_)) {
      std::swap(header_, other.header_);
      std::swap(size_, other.size_);
      return;
    }
    for (iterator position = other.begin(); position != other.end();
         ++position) {
      __insert_hint(end(), __new(std::move(const_cast<Value &>(*position))));
    }
    other.clear();
  }

  static const Key &__key(const Link *link) {
    return KeyOf::key(static_cast<const Node *>(link)->value);
  }

  template <class K> Link *__lower_bound(const K &key) const {
    Link *bound = header_;
    Link *link = header_->parent;
    while (link != nullptr) {
      if (!compare_(__key(link), key)) {
        bound = link;
        link = link->left;
      } else {
        link = link->right;
      }
    }
    return bound;
  }
  template <class K> Link *__upper_bound(const K &key) const {
    Link *bound = header_;
    Link *link = header_->parent;
    while (link != nullptr) {
      if (compare_(key, __key(link))) {
        bound = link;
        link = link->left;
      } else {
        link = link->right;
      }
    }
    return bound;
  }
  template <class K> Link *__find(const K &key) const {
    Link *bound = __lower_bound(key);
    return bound == header_ || compare_(key, __key(bound)) ? header_ : bound;
  }
  template <class K> size_type __count(const K &key) const {
    Link *last = __upper_bound(key);
    size_type count = 0;
    for (Link *link = __lower_bound(key); link != last;
         link = std::__cpp2rust_tree_next(link)) {
      ++count;
    }
    return count;
  }

  // The node whose child a new node with the key becomes.
  Link *__parent(const Key &key) const {
    Link *parent = header_;
    Link *link = header_->parent;
    while (link != nullptr) {
      parent = link;
      link = compare_(key, __key(link)) ? link->left : link->right;
    }
    return parent;
  }
  // The same, or null if the tree has the key.
  Link *__unique_parent(const Key &key) const {
    Link *parent = header_;
    Link *link = header_->parent;
    bool left = true;
    while (link != nullptr) {
      parent = link;
      left = compare_(key, __key(link));
      link = left ? link->left : link->right;
    }
    Link *previous = parent;
    if (left) {
      if (parent == header_->left) {
        return parent;
      }
      previous = std::__cpp2rust_tree_previous(parent);
    }
    return compare_(__key(previous), key) ? parent : nullptr;
  }

  iterator __attach(Link *parent, Node *node) {
    bool left =
        parent == header_ || compare_(KeyOf::key(node->value), __key(parent));
    std::__cpp2rust_tree_insert(header_, parent, left, node);
    ++size_;
    return iterator(node);
  }

  __insert_result __insert_node(Node *node) {
    if constexpr (Unique) {
      Link *parent = __unique_parent(KeyOf::key(node->value));
      if (parent == nullptr) {
        iterator position = lower_bound(KeyOf::key(node->value));
        __delete(node);
        return pair<iterator, bool>(position, false);
      }
      return pair<iterator, bool>(__attach(parent, node), true);
    } else {
      return __attach(__parent(KeyOf::key(node->value)), node);
    }
  }

  iterator __insert_hint(const_iterator hint, Node *node) {
    if constexpr (Unique) {
      return __insert_node(node).first;
    } else {
      const Key &key = KeyOf::key(node->value);
      Link *next = hint.__link_;
      if (next != header_ && compare_(__key(next), key)) {
        // After the hint: as close to it as the order allows.
        next = __lower_bound(key);
      } else if (next != header_->left &&
                 compare_(key, __key(std::__cpp2rust_tree_previous(next)))) {
        next = __upper_bound(key);
      }
      bool left = next == header_ ? size_ == 0 : next->left == nullptr;
      std::__cpp2rust_tree_insert(
          header_, left ? next : std::__cpp2rust_tree_previous(next), left,
          node);
      ++size_;
      return iterator(node);
    }
  }

  void __reset() {
    header_->parent = nullptr;
    header_->left = header_;
    header_->right = header_;
    size_ = 0;
  }

  void __destroy(Link *link) {
    while (link != nullptr) {
      __destroy(link->right);
      Link *left = link->left;
      __delete(static_cast<Node *>(link));
      link = left;
    }
  }

  Link *__copy(const Link *from, Link *parent) {
    Link *top = nullptr;
    while (from != nullptr) {
      Link *link = __new(static_cast<const Node *>(from)->value);
      link->red = from->red;
      link->parent = parent;
      if (top == nullptr) {
        top = link;
      } else {
        parent->left = link;
      }
      link->right = __copy(from->right, link);
      parent = link;
      from = from->left;
    }
    return top;
  }

  void __copy_from(const __cpp2rust_tree &other) {
    if (other.size_ == 0) {
      return;
    }
    header_->parent = __copy(other.header_->parent, header_);
    header_->left = header_->parent;
    while (header_->left->left != nullptr) {
      header_->left = header_->left->left;
    }
    header_->right = header_->parent;
    while (header_->right->right != nullptr) {
      header_->right = header_->right->right;
    }
    size_ = other.size_;
  }

  Link *header_;
  size_type size_;
  Compare compare_;
  Alloc allocator_;
};
} // namespace std

#endif
