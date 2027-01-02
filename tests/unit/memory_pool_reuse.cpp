// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A pool that links its free blocks, and conversions to any type.
#include <array>
#include <cstdio>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>
// A pool whose free blocks hold the links of a list, over destroyed objects.
class Pool {
  union Item {
    Item *next;
    char data[64];
  };
  struct Block {
    Item items[4];
  };
  std::vector<Block *> blocks_;
  Item *free_ = nullptr;

public:
  int reused = 0;
  ~Pool() {
    for (Block *block : blocks_) {
      delete block;
    }
  }
  void *allocate() {
    if (!free_) {
      Block *block = new Block;
      blocks_.push_back(block);
      for (int i = 0; i < 3; ++i) {
        block->items[i].next = &block->items[i + 1];
      }
      block->items[3].next = nullptr;
      free_ = block->items;
    } else {
      ++reused;
    }
    Item *item = free_;
    free_ = item->next;
    return item;
  }
  void release(void *memory) {
    Item *item = static_cast<Item *>(memory);
    item->next = free_;
    free_ = item;
  }
};
struct Node {
  Pool *pool = nullptr;
  virtual ~Node() {}
  virtual std::string name() const = 0;
};
struct Text : Node {
  std::string text;
  explicit Text(std::string t) : text(std::move(t)) {}
  std::string name() const override { return "text " + text; }
};
struct Number : Node {
  int value;
  explicit Number(int v) : value(v) {}
  ~Number() override { printf("~%d ", value); }
  std::string name() const override { return std::to_string(value); }
};
template <class T, class... Args> Node *create(Pool &pool, Args... args) {
  static_assert(sizeof(T) <= 64, "");
  T *node = new (pool.allocate()) T(args...);
  node->pool = &pool;
  return node;
}
void destroy(Node *node) {
  Pool *pool = node->pool;
  node->~Node();
  pool->release(node);
}
// A class that converts to any type with a default constructor.
struct Anything {
  template <class T,
            std::enable_if_t<std::is_default_constructible<T>::value, int> = 0>
  operator T() const {
    return T();
  }
  friend bool operator<(const Anything &, const Anything &) { return false; }
};
template <class C> bool room(const C &c, std::size_t used) {
  return c.size() - used < 13 && used + 1 < c.size() - 1;
}
int main() {
  Pool pool;
  for (int round = 0; round < 3; ++round) {
    Node *a = create<Text>(pool, std::string("abc"));
    Node *b = create<Number>(pool, round);
    printf("%s, %s\n", a->name().c_str(), b->name().c_str());
    destroy(a);
    Node *c = create<Number>(pool, 10 + round);
    Node *d = create<Text>(pool, std::string(30, 'x'));
    printf("%s, %s\n", c->name().c_str(), d->name().c_str());
    destroy(d);
    destroy(b);
    destroy(c);
  }
  printf("\n%d\n", pool.reused);
  std::pair<std::string, Anything> p("k", {}), q("l", {});
  printf("%d %d\n", p < q, q < p);
  std::array<char, 16> buffer{{}};
  printf("%d\n", room(buffer, 5));
}
