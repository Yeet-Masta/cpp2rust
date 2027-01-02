// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static objects that their constructors store the addresses of.
#include <cstdio>
// statics that hold their own address, set by their constructors
struct Self {
  static Self self;
  Self *p;
  constexpr Self() : p(&self) {}
  int id() const { return p == &self; }
};
Self Self::self;
constexpr Self other;
struct Ring {
  Ring *next, *prev;
  int n;
  constexpr Ring(int n) : next(this), prev(this), n(n) {}
  void add(Ring &r) {
    r.next = next;
    r.prev = this;
    next->prev = &r;
    next = &r;
  }
};
Ring head(0);
static Ring tail(9);
struct Holder {
  static Ring ring;
};
Ring Holder::ring(3);
struct Link {
  Link *to;
};
extern Link b;
Link a = {&b}, b = {&a};
int main() {
  printf("%d %d %d\n", Self::self.id(), other.id(), other.p == &Self::self);
  Ring x(1), y(2);
  head.add(x);
  head.add(y);
  for (Ring *r = head.next; r != &head; r = r->next)
    printf("%d ", r->n);
  printf("%d %d %d\n", tail.next == &tail, Holder::ring.prev->n,
         a.to->to == &a);
  static Ring local(5);
  printf("%d\n", local.next->prev->n);
}
