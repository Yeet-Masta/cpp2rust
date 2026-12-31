// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static objects that hold their own address are constructed where they stay.

#include <cassert>

struct Base {
  int value = 7;
  Base *self = this;
  virtual ~Base() {}
};
struct Derived : virtual Base {
  int added;
  explicit Derived(int added) : added(added) {}
  int sum() const { return self == this ? value + added : -1; }
};
struct List {
  List *next;
  List *previous;
  List() : next(this), previous(this) {}
  bool empty() const { return next == this; }
  void insert(List &node) {
    node.next = next;
    node.previous = this;
    next->previous = &node;
    next = &node;
  }
};
struct Buffer {
  char chars[4];
  char *end;
  Buffer() : chars{}, end(chars) {}
  void push(char c) { *end++ = c; }
  long size() const { return end - chars; }
};
struct Holder {
  int id;
  Buffer buffer;
  Holder() : id(1) {}
};
struct Registered;
Registered *first = nullptr;
struct Registered {
  Registered *next;
  int id;
  explicit Registered(int id) : next(first), id(id) { first = this; }
  ~Registered() { first = nullptr; }
};

inline Derived one(3);
static Derived two(4);
List list;
List pair[2];
Holder holder;
Registered r1(1);
Registered r2(2);

struct Class {
  static List list;
};
List Class::list;

int count() {
  static Buffer buffer;
  buffer.push('a');
  return static_cast<int>(buffer.size());
}

int main() {
  assert(one.sum() == 10);
  assert(two.sum() == 11);
  assert(list.empty());
  List node;
  list.insert(node);
  assert(!list.empty() && node.next == &list && list.previous == &node);
  assert(pair[0].empty() && pair[1].empty());
  assert(Class::list.empty());
  holder.buffer.push('x');
  assert(holder.buffer.size() == 1 && holder.buffer.chars[0] == 'x');
  assert(first == &r2 && r2.next == &r1 && r1.next == nullptr);
  assert(count() == 1 && count() == 2);
  return 0;
}
