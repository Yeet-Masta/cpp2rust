// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once
#include <cstdint>
#include <set>
#include <utility>
#include <vector>
template <typename K> class List {
  struct Node;

public:
  List();
  void add(const K &k);
  class Iter {
  public:
    explicit Iter(const List *l);
    bool ok() const;
    void next();
    const K &key() const;

  private:
    const List *list_;
    Node *node_;
  };

private:
  Node *make(const K &k, Node *n);
  Node *head_;
};
template <typename K> struct List<K>::Node {
  explicit Node(const K &k) : key(k) {}
  K const key;
  Node *get() { return next_; }
  void set(Node *n) { next_ = n; }

private:
  Node *next_ = nullptr;
};
template <typename K> List<K>::List() : head_(nullptr) {}
template <typename K>
typename List<K>::Node *List<K>::make(const K &k, Node *n) {
  Node *r = new Node(k);
  r->set(n);
  return r;
}
template <typename K> void List<K>::add(const K &k) { head_ = make(k, head_); }
template <typename K>
List<K>::Iter::Iter(const List *l) : list_(l), node_(l->head_) {}
template <typename K> bool List<K>::Iter::ok() const {
  return node_ != nullptr;
}
template <typename K> void List<K>::Iter::next() { node_ = node_->get(); }
template <typename K> const K &List<K>::Iter::key() const { return node_->key; }
struct Table {
  void add(int i);
  int sum();
  List<int> list;
};
struct Edit {
  std::set<std::pair<int, std::uint64_t>> gone;
  std::vector<std::pair<int, std::uint64_t>> moved;
  void remove(int level, std::uint64_t file) {
    gone.insert(std::make_pair(level, file));
  }
  void clear();
  void move(int level, std::uint64_t n);
};
