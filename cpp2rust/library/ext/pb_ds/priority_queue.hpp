// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// __gnu_pbds::priority_queue, a pairing heap with any tag.
#ifndef CPP2RUST_LIBRARY_PB_DS_PRIORITY_QUEUE
#define CPP2RUST_LIBRARY_PB_DS_PRIORITY_QUEUE

#include <ext/pb_ds/detail/cpp2rust_tags.hpp>
#include <iterator>
#include <memory>

// Not a system header, even if one includes it.
# 15 "priority_queue.hpp"
namespace __gnu_pbds {
namespace detail {
template <class Value> struct __heap_node {
  explicit __heap_node(const Value &value) : value(value) {}
  Value value;
  __heap_node *child = nullptr;
  __heap_node *sibling = nullptr;
  // The previous sibling, or the parent of the first one.
  __heap_node *previous = nullptr;
};

template <class Value> class __heap_iterator {
public:
  typedef std::forward_iterator_tag iterator_category;
  typedef Value value_type;
  typedef std::ptrdiff_t difference_type;
  typedef const Value *pointer;
  typedef const Value &reference;

  __heap_iterator() : node_(nullptr) {}
  explicit __heap_iterator(__heap_node<Value> *node) : node_(node) {}
  reference operator*() const { return node_->value; }
  pointer operator->() const { return &node_->value; }
  __heap_iterator &operator++() {
    if (node_->child) {
      node_ = node_->child;
      return *this;
    }
    while (!node_->sibling) {
      // The parent of the siblings.
      while (node_->previous && node_->previous->child != node_) {
        node_ = node_->previous;
      }
      node_ = node_->previous;
      if (!node_) {
        return *this;
      }
    }
    node_ = node_->sibling;
    return *this;
  }
  __heap_iterator operator++(int) {
    auto old = *this;
    ++*this;
    return old;
  }
  bool operator==(const __heap_iterator &other) const {
    return node_ == other.node_;
  }
  bool operator!=(const __heap_iterator &other) const {
    return node_ != other.node_;
  }
  __heap_node<Value> *__node() const { return node_; }

private:
  __heap_node<Value> *node_;
};
} // namespace detail

template <class Value, class Compare = std::less<Value>,
          class Tag = pairing_heap_tag, class Allocator = std::allocator<char>>
class priority_queue {
  typedef detail::__heap_node<Value> Node;

public:
  typedef Tag container_category;
  typedef Allocator allocator_type;
  typedef Compare cmp_fn;
  typedef Value value_type;
  typedef Value &reference;
  typedef const Value &const_reference;
  typedef std::size_t size_type;
  typedef std::ptrdiff_t difference_type;
  typedef detail::__heap_iterator<Value> iterator;
  typedef iterator const_iterator;
  typedef iterator point_iterator;
  typedef iterator point_const_iterator;

  priority_queue() : root_(nullptr), size_(0), compare_() {}
  explicit priority_queue(const Compare &compare)
      : root_(nullptr), size_(0), compare_(compare) {}
  template <class It>
  priority_queue(It first, It last, const Compare &compare = Compare())
      : root_(nullptr), size_(0), compare_(compare) {
    copy_from_range(first, last);
  }
  priority_queue(const priority_queue &other)
      : root_(nullptr), size_(0), compare_(other.compare_) {
    copy_from_range(other.begin(), other.end());
  }
  priority_queue &operator=(const priority_queue &other) {
    if (this != &other) {
      priority_queue copy(other);
      swap(copy);
    }
    return *this;
  }
  ~priority_queue() { clear(); }

  void swap(priority_queue &other) {
    std::swap(root_, other.root_);
    std::swap(size_, other.size_);
    std::swap(compare_, other.compare_);
  }
  template <class It> void copy_from_range(It first, It last) {
    for (; first != last; ++first) {
      push(*first);
    }
  }

  Compare &get_cmp_fn() { return compare_; }
  const Compare &get_cmp_fn() const { return compare_; }
  bool empty() const { return size_ == 0; }
  size_type size() const { return size_; }
  size_type max_size() const { return size_type(-1) / sizeof(Node); }
  iterator begin() const { return iterator(root_); }
  iterator end() const { return iterator(); }
  const_reference top() const { return root_->value; }

  point_iterator push(const_reference value) {
    auto *node = new Node(value);
    root_ = merge(root_, node);
    ++size_;
    return point_iterator(node);
  }
  void pop() {
    auto *old = root_;
    root_ = merge_siblings(old->child);
    delete old;
    --size_;
  }
  void modify(point_iterator it, const_reference value) {
    auto *node = it.__node();
    take_out(node);
    node->value = value;
    root_ = merge(root_, node);
  }
  void erase(point_iterator it) {
    take_out(it.__node());
    delete it.__node();
    --size_;
  }
  template <class Predicate> size_type erase_if(Predicate predicate) {
    priority_queue rest(compare_);
    size_type old_size = size_;
    for (; !empty(); pop()) {
      if (!predicate(top())) {
        rest.push(top());
      }
    }
    swap(rest);
    return old_size - size_;
  }
  // Moves the elements of `other` here.
  void join(priority_queue &other) {
    root_ = merge(root_, other.root_);
    size_ += other.size_;
    other.root_ = nullptr;
    other.size_ = 0;
  }
  template <class Predicate>
  void split(Predicate predicate, priority_queue &other) {
    other.clear();
    priority_queue rest(compare_);
    for (; !empty(); pop()) {
      if (predicate(top())) {
        other.push(top());
      } else {
        rest.push(top());
      }
    }
    swap(rest);
  }
  void clear() {
    while (!empty()) {
      pop();
    }
  }

private:
  Node *merge(Node *a, Node *b) {
    if (!a || !b) {
      return a ? a : b;
    }
    if (compare_(a->value, b->value)) {
      std::swap(a, b);
    }
    b->sibling = a->child;
    if (b->sibling) {
      b->sibling->previous = b;
    }
    b->previous = a;
    a->child = b;
    return a;
  }

  // Merges pairs of the siblings, and then all pairs from the last one.
  Node *merge_siblings(Node *first) {
    Node *pairs = nullptr;
    while (first) {
      auto *a = first;
      auto *b = a->sibling;
      first = b ? b->sibling : nullptr;
      a->sibling = a->previous = nullptr;
      if (b) {
        b->sibling = b->previous = nullptr;
      }
      auto *merged = merge(a, b);
      merged->sibling = pairs;
      pairs = merged;
    }
    Node *result = nullptr;
    while (pairs) {
      auto *next = pairs->sibling;
      pairs->sibling = nullptr;
      result = merge(result, pairs);
      pairs = next;
    }
    return result;
  }

  // Takes the node, without its children, out of the heap.
  void take_out(Node *node) {
    auto *children = merge_siblings(node->child);
    node->child = nullptr;
    if (node == root_) {
      root_ = children;
      return;
    }
    if (node->previous->child == node) {
      node->previous->child = node->sibling;
    } else {
      node->previous->sibling = node->sibling;
    }
    if (node->sibling) {
      node->sibling->previous = node->previous;
    }
    node->sibling = node->previous = nullptr;
    root_ = merge(root_, children);
  }

  Node *root_;
  size_type size_;
  Compare compare_;
};
} // namespace __gnu_pbds
#endif
