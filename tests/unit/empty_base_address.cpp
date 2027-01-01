// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The address of an object is the one of its empty bases, at each level.

#include <cstdio>
template <class D> struct Mix {
  const D *thiz() const { return static_cast<const D *>(this); }
  int a() const { return thiz()->x; }
};
template <class D> struct Next {
  D *thiz() { return static_cast<D *>(this); }
  void inc() { thiz()->x++; }
};
template <class D> struct Both : Mix<D>, Next<D> {};
struct P : Both<P> {
  int x = 3;
  int y = 4;
};
struct Q : Both<Q>, P {
  long z = 5;
};
union EU {};
struct HasEU {
  EU e;
  int k = 9;
};
int main() {
  P p;
  p.inc();
  p.inc();
  std::printf("%d %d %d\n", p.a(),
              (void *)&p == (void *)static_cast<Next<P> *>(&p),
              (void *)&p == (void *)static_cast<Mix<P> *>(&p));
  Both<P> &b = p;
  Next<P> &n = b;
  n.inc();
  Mix<P> &m = b;
  std::printf("%d %zu\n", m.a(), sizeof(P));
  Q q;
  static_cast<P &>(q).inc();
  std::printf("%d %ld %zu %d\n", static_cast<P &>(q).a(), q.z, sizeof(Q),
              (void *)&q == (void *)static_cast<P *>(&q));
  EU u{};
  EU v = u;
  (void)v;
  HasEU h;
  std::printf("%d %zu %zu\n", h.k, sizeof(EU), sizeof(HasEU));
}
