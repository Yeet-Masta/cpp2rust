// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Overriders that return pointers to classes derived from virtual bases.

#include <cstdio>
#include <initializer_list>

struct Node {
  int id = 1;
  virtual Node *self() { return this; }
  virtual Node &ref() { return *this; }
  virtual ~Node() = default;
};
struct Plain {
  int plain = 5;
};
struct Left : virtual Node, virtual Plain {
  int left = 2;
  Left *self() override { return this; }
  virtual Plain *base() { return nullptr; }
};
struct Right : virtual Node {
  int right = 3;
  Right *self() override { return this; }
};
struct Both : Left, Right {
  int both = 4;
  Both *self() override { return this; }
  Both &ref() override { return *this; }
  Left *base() override { return this; }
};
struct Last : Both {
  int last = 6;
  Last *self() override { return this; }
};
template <class T> static int probe(T *t) { return t->self()->id; }
int main() {
  Last last;
  Both both;
  Left left;
  for (Both *b : {static_cast<Both *>(&last), &both}) {
    Node *n = b;
    Left *l = b;
    Right *r = b;
    printf("%d %d %d %d ", n->self() == n, l->self()->left, r->self()->right,
           b->self()->both);
    printf("%d %d ", n->ref().id, b->ref().both);
    printf("%d %d %d\n", l->base()->plain, b->base()->left,
           probe(l) + probe(r));
  }
  Left *l = &left;
  printf("%d %d %d\n", l->base() == nullptr, l->self()->left,
         last.self()->last);
}
