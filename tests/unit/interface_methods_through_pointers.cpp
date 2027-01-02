// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Overriders of interfaces that are called through pointers to their classes.

#include <cstdio>

struct Shape {
  virtual void scale(int k) = 0;
  virtual int area() const = 0;
};
struct Square : Shape {
  int s = 1;
  void scale(int k) override { s *= k; }
  int area() const override { return s * s; }
  void twice() {
    scale(2);
    this->scale(2);
  }
  Square *self() { return this; }
};
struct Counter : Shape {
  int n = 0;
  void scale(int) override {
    ++n;
    area();
  }
  int area() const override { return n; }
};
static int grow(Square *s, int k) {
  s->scale(k);
  return k + 1;
}
int main() {
  (new Square())->scale(2);
  Square *b = new Square;
  b->scale(3);
  (*b).scale(2);
  b->twice();
  b->self()->scale(grow(b, 2));
  printf("%d %d\n", b->s, b->area());
  Square l;
  l.scale(2);
  grow(&l, 3);
  (&l)->scale(1);
  Shape *shape = &l;
  shape->scale(2);
  printf("%d %d\n", l.area(), shape->area());
  Counter counters[2];
  counters[1].scale(1);
  Counter *c = counters;
  c[1].scale(1);
  (++c)->scale(1);
  (c - 1)->scale(1);
  Counter().scale(2);
  printf("%d %d\n", counters[0].n, counters[1].n);
}
