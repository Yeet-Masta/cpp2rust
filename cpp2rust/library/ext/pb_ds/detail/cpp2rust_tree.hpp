// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// __gnu_pbds::tree, a balanced tree whose nodes know the sizes of their
// subtrees. All tags give the same tree.
#ifndef CPP2RUST_LIBRARY_PB_DS_TREE
#define CPP2RUST_LIBRARY_PB_DS_TREE

#include <ext/pb_ds/detail/cpp2rust_tags.hpp>
#include <iterator>
#include <memory>

// Not a system header, even if one includes it.
# 16 "tree.hpp"
namespace __gnu_pbds {
namespace detail {
struct __tree_node_base {
  __tree_node_base *left = nullptr;
  __tree_node_base *right = nullptr;
  __tree_node_base *parent = nullptr;
  std::size_t size = 1;
  int height = 1;
};

template <class Value> struct __tree_node : __tree_node_base {
  explicit __tree_node(const Value &value) : value(value) {}
  Value value;
};

inline std::size_t __size_of(const __tree_node_base *node) {
  return node ? node->size : 0;
}
inline int __height_of(const __tree_node_base *node) {
  return node ? node->height : 0;
}

inline __tree_node_base *__next(__tree_node_base *node) {
  if (node->right) {
    node = node->right;
    while (node->left) {
      node = node->left;
    }
    return node;
  }
  while (node == node->parent->right) {
    node = node->parent;
  }
  return node->parent;
}

inline __tree_node_base *__previous(__tree_node_base *node) {
  if (node->left) {
    node = node->left;
    while (node->right) {
      node = node->right;
    }
    return node;
  }
  while (node == node->parent->left) {
    node = node->parent;
  }
  return node->parent;
}

inline void __update(__tree_node_base *node) {
  int left = __height_of(node->left), right = __height_of(node->right);
  node->height = (left < right ? right : left) + 1;
  node->size = __size_of(node->left) + __size_of(node->right) + 1;
}

inline void __replace(__tree_node_base *node, __tree_node_base *other) {
  auto *parent = node->parent;
  if (parent->left == node) {
    parent->left = other;
  } else {
    parent->right = other;
  }
  if (other) {
    other->parent = parent;
  }
}

// Each returns the node that takes the place of `node`.
inline __tree_node_base *__rotate_left(__tree_node_base *node) {
  auto *top = node->right;
  __replace(node, top);
  node->right = top->left;
  if (node->right) {
    node->right->parent = node;
  }
  top->left = node;
  node->parent = top;
  __update(node);
  __update(top);
  return top;
}
inline __tree_node_base *__rotate_right(__tree_node_base *node) {
  auto *top = node->left;
  __replace(node, top);
  node->left = top->right;
  if (node->left) {
    node->left->parent = node;
  }
  top->right = node;
  node->parent = top;
  __update(node);
  __update(top);
  return top;
}

// Balances the nodes from `node` to the root, below `header`.
inline void __rebalance(__tree_node_base *node, __tree_node_base *header) {
  for (; node != header; node = node->parent) {
    __update(node);
    int balance = __height_of(node->left) - __height_of(node->right);
    if (balance > 1) {
      if (__height_of(node->left->left) < __height_of(node->left->right)) {
        __rotate_left(node->left);
      }
      node = __rotate_right(node);
    } else if (balance < -1) {
      if (__height_of(node->right->right) < __height_of(node->right->left)) {
        __rotate_right(node->right);
      }
      node = __rotate_left(node);
    }
  }
}

template <class Value, bool IsConst> class __tree_iterator {
public:
  typedef std::bidirectional_iterator_tag iterator_category;
  typedef Value value_type;
  typedef std::ptrdiff_t difference_type;
  typedef typename std::conditional<IsConst, const Value, Value>::type *pointer;
  typedef
      typename std::conditional<IsConst, const Value, Value>::type &reference;

  __tree_iterator() : node_(nullptr) {}
  explicit __tree_iterator(__tree_node_base *node) : node_(node) {}
  template <bool C, class = typename std::enable_if<IsConst && !C>::type>
  __tree_iterator(const __tree_iterator<Value, C> &other)
      : node_(other.__node()) {}

  reference operator*() const {
    return static_cast<__tree_node<Value> *>(node_)->value;
  }
  pointer operator->() const {
    return &static_cast<__tree_node<Value> *>(node_)->value;
  }
  __tree_iterator &operator++() {
    node_ = detail::__next(node_);
    return *this;
  }
  __tree_iterator operator++(int) {
    auto old = *this;
    ++*this;
    return old;
  }
  __tree_iterator &operator--() {
    node_ = detail::__previous(node_);
    return *this;
  }
  __tree_iterator operator--(int) {
    auto old = *this;
    --*this;
    return old;
  }
  __tree_node_base *__node() const { return node_; }

private:
  __tree_node_base *node_;
};
template <class Value, bool C1, bool C2>
bool operator==(const __tree_iterator<Value, C1> &a,
                const __tree_iterator<Value, C2> &b) {
  return a.__node() == b.__node();
}
template <class Value, bool C1, bool C2>
bool operator!=(const __tree_iterator<Value, C1> &a,
                const __tree_iterator<Value, C2> &b) {
  return a.__node() != b.__node();
}
} // namespace detail

// The policies that update the nodes, of which the tree only has the sizes.
template <class NodeCIt, class NodeIt, class Compare, class Allocator>
struct null_node_update {};
template <class NodeCIt, class NodeIt, class Compare, class Allocator>
struct tree_order_statistics_node_update {};

template <class Key, class Mapped, class Compare = std::less<Key>,
          class Tag = rb_tree_tag,
          template <class, class, class, class> class NodeUpdate =
              null_node_update,
          class Allocator = std::allocator<char>>
class tree {
  typedef detail::__entry<Key, Mapped> Entry;
  typedef detail::__tree_node_base Base;
  static_assert(
      std::is_same<NodeUpdate<int, int, int, int>,
                   null_node_update<int, int, int, int>>::value ||
          std::is_same<
              NodeUpdate<int, int, int, int>,
              tree_order_statistics_node_update<int, int, int, int>>::value,
      "only the node updates of the library are supported");

public:
  typedef Tag container_category;
  typedef Allocator allocator_type;
  typedef Compare cmp_fn;
  typedef Key key_type;
  typedef const Key &key_const_reference;
  typedef Mapped mapped_type;
  typedef typename Entry::value_type value_type;
  typedef value_type *pointer;
  typedef const value_type *const_pointer;
  typedef value_type &reference;
  typedef const value_type &const_reference;
  typedef std::size_t size_type;
  typedef std::ptrdiff_t difference_type;
  typedef detail::__tree_iterator<value_type, true> const_iterator;
  typedef detail::__tree_iterator<value_type, Entry::__is_set> iterator;
  typedef iterator point_iterator;
  typedef const_iterator point_const_iterator;
  typedef std::reverse_iterator<iterator> reverse_iterator;
  typedef std::reverse_iterator<const_iterator> const_reverse_iterator;

private:
  typedef detail::__tree_node<value_type> Node;

public:
  tree() : header_(new Base), compare_() {}
  explicit tree(const Compare &compare)
      : header_(new Base), compare_(compare) {}
  template <class It> tree(It first, It last) : header_(new Base), compare_() {
    copy_from_range(first, last);
  }
  template <class It>
  tree(It first, It last, const Compare &compare)
      : header_(new Base), compare_(compare) {
    copy_from_range(first, last);
  }
  tree(const tree &other) : header_(new Base), compare_(other.compare_) {
    copy_from_range(other.begin(), other.end());
  }
  tree &operator=(const tree &other) {
    if (this != &other) {
      tree copy(other);
      swap(copy);
    }
    return *this;
  }
  ~tree() {
    clear();
    delete header_;
  }

  void swap(tree &other) {
    std::swap(header_, other.header_);
    std::swap(compare_, other.compare_);
  }

  template <class It> void copy_from_range(It first, It last) {
    for (; first != last; ++first) {
      insert(*first);
    }
  }

  Compare &get_cmp_fn() { return compare_; }
  const Compare &get_cmp_fn() const { return compare_; }

  bool empty() const { return !header_->left; }
  size_type size() const { return detail::__size_of(header_->left); }
  size_type max_size() const { return size_type(-1) / sizeof(Node); }

  iterator begin() { return iterator(first()); }
  const_iterator begin() const { return const_iterator(first()); }
  iterator end() { return iterator(header_); }
  const_iterator end() const { return const_iterator(header_); }
  reverse_iterator rbegin() { return reverse_iterator(end()); }
  const_reverse_iterator rbegin() const {
    return const_reverse_iterator(end());
  }
  reverse_iterator rend() { return reverse_iterator(begin()); }
  const_reverse_iterator rend() const {
    return const_reverse_iterator(begin());
  }

  point_iterator find(const Key &key) { return iterator(find_node(key)); }
  point_const_iterator find(const Key &key) const {
    return const_iterator(find_node(key));
  }
  point_iterator lower_bound(const Key &key) { return iterator(lower(key)); }
  point_const_iterator lower_bound(const Key &key) const {
    return const_iterator(lower(key));
  }
  point_iterator upper_bound(const Key &key) { return iterator(upper(key)); }
  point_const_iterator upper_bound(const Key &key) const {
    return const_iterator(upper(key));
  }

  // The element that `order` others are less than.
  iterator find_by_order(size_type order) { return iterator(nth(order)); }
  const_iterator find_by_order(size_type order) const {
    return const_iterator(nth(order));
  }
  size_type order_of_key(const Key &key) const {
    size_type order = 0;
    auto *node = header_->left;
    while (node) {
      if (compare_(key_of(node), key)) {
        order += detail::__size_of(node->left) + 1;
        node = node->right;
      } else {
        node = node->left;
      }
    }
    return order;
  }

  std::pair<point_iterator, bool> insert(const_reference value) {
    const Key &key = Entry::__key(value);
    auto *parent = header_;
    auto *node = header_->left;
    bool is_left = true;
    while (node) {
      parent = node;
      if (compare_(key, key_of(node))) {
        node = node->left;
        is_left = true;
      } else if (compare_(key_of(node), key)) {
        node = node->right;
        is_left = false;
      } else {
        return std::pair<point_iterator, bool>(iterator(node), false);
      }
    }
    auto *added = new Node(value);
    added->parent = parent;
    if (is_left) {
      parent->left = added;
    } else {
      parent->right = added;
    }
    detail::__rebalance(added, header_);
    return std::pair<point_iterator, bool>(iterator(added), true);
  }

  typename Entry::__mapped_reference operator[](const Key &key) {
    return Entry::__mapped(*insert(Entry::__make(key)).first);
  }

  bool erase(const Key &key) {
    auto *node = find_node(key);
    if (node == header_) {
      return false;
    }
    remove(node);
    return true;
  }
  iterator erase(iterator it) {
    auto *next = detail::__next(it.__node());
    remove(it.__node());
    return iterator(next);
  }
  template <class Predicate> size_type erase_if(Predicate predicate) {
    size_type erased = 0;
    for (auto it = begin(); it != end();) {
      if (predicate(*it)) {
        it = erase(it);
        ++erased;
      } else {
        ++it;
      }
    }
    return erased;
  }
  void clear() {
    destroy(header_->left);
    header_->left = nullptr;
  }

  // Moves the elements of `other`, which are all less or all greater, here.
  void join(tree &other) {
    copy_from_range(other.begin(), other.end());
    other.clear();
  }
  // Moves the elements that are greater than the key to `other`.
  void split(const Key &key, tree &other) {
    other.clear();
    for (auto it = upper_bound(key); it != end(); it = erase(it)) {
      other.insert(*it);
    }
  }

private:
  static const Key &key_of(const Base *node) {
    return Entry::__key(static_cast<const Node *>(node)->value);
  }

  Base *first() const {
    auto *node = header_;
    while (node->left) {
      node = node->left;
    }
    return node;
  }
  Base *lower(const Key &key) const {
    auto *result = header_;
    for (auto *node = header_->left; node;) {
      if (compare_(key_of(node), key)) {
        node = node->right;
      } else {
        result = node;
        node = node->left;
      }
    }
    return result;
  }
  Base *upper(const Key &key) const {
    auto *result = header_;
    for (auto *node = header_->left; node;) {
      if (compare_(key, key_of(node))) {
        result = node;
        node = node->left;
      } else {
        node = node->right;
      }
    }
    return result;
  }
  Base *find_node(const Key &key) const {
    auto *node = lower(key);
    return node != header_ && compare_(key, key_of(node)) ? header_ : node;
  }
  Base *nth(size_type order) const {
    auto *node = header_->left;
    while (node) {
      auto left = detail::__size_of(node->left);
      if (order == left) {
        return node;
      }
      if (order < left) {
        node = node->left;
      } else {
        order -= left + 1;
        node = node->right;
      }
    }
    return header_;
  }

  void remove(Base *node) {
    auto *changed = node->parent;
    if (!node->left) {
      detail::__replace(node, node->right);
    } else if (!node->right) {
      detail::__replace(node, node->left);
    } else {
      // The next node takes its place.
      auto *next = detail::__next(node);
      changed = next->parent == node ? next : next->parent;
      detail::__replace(next, next->right);
      next->left = node->left;
      next->left->parent = next;
      next->right = node->right;
      if (next->right) {
        next->right->parent = next;
      }
      detail::__replace(node, next);
    }
    detail::__rebalance(changed, header_);
    delete static_cast<Node *>(node);
  }
  void destroy(Base *node) {
    if (node) {
      destroy(node->left);
      destroy(node->right);
      delete static_cast<Node *>(node);
    }
  }

  // Its left subtree is the tree, and it is the end.
  Base *header_;
  Compare compare_;
};
} // namespace __gnu_pbds
#endif
