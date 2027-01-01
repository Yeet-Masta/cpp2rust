// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Accesses to an array at the end of a longer object.

#include <cstdio>
#include <cstdlib>
struct C {
  int v;
  int get() const { return v; }
};
struct A {
  int n;
  int a[1];
};
struct B {
  int n;
  C a[1];
};
template <class T> struct D {
  int n;
  T a[1];
};
int main() {
  void *m = std::calloc(64, 1);
  A *a = (A *)m;
  B *b = (B *)m;
  D<C> *d = (D<C> *)m;
  D<int> *e = (D<int> *)m;
  a->a[1] = 3;
  int k = 1;
  std::printf("%d\n", a->a[1]);
  std::printf("%d\n", b->a[1].v);
  std::printf("%d\n", b->a[1].get());
  std::printf("%d\n", d->a[1].v);
  std::printf("%d\n", d->a[1].get());
  std::printf("%d\n", e->a[1]);
  std::printf("%d\n", e->a[k]);
  std::printf("%d\n", b->a[k].get());
  int *p = &e->a[1];
  C *q = &d->a[1];
  const C &r = b->a[k];
  C s = d->a[k];
  std::printf("%d %d %d %d\n", *p, q->v, r.v, s.v);
}
