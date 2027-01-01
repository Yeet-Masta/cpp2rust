// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Calls of destructors that are defaulted.

#include <cstdio>
#include <cstdlib>
#include <memory>
#include <new>
struct N {
  int *p = nullptr;
  N() {}
  N(N &&o) noexcept : p(o.p) { o.p = nullptr; }
  ~N() {
    if (p)
      (*p)++;
  }
};
struct W {
  N a;
  int x = 3;
  N b;
  W() = default;
  W(const W &) = delete;
  W(W &&) = default;
  ~W() = default;
};
struct P {
  N a;
  virtual int f() { return 1; }
  virtual ~P() = default;
};
struct Q : P {
  N b;
  int f() override { return 2; }
  ~Q() = default;
};
struct R : Q {
  N c;
};
template <class T> struct Item {
  T value;
  const T *ptr() const { return std::addressof(value); }
  bool get(const T **out) {
    *out = std::addressof(value);
    return true;
  }
  bool get2(const T **out) {
    *out = &value;
    return true;
  }
};
template <class T> void end(T *p) { p--->~T(); }
int main() {
  int c = 0;
  W *w = (W *)std::malloc(2 * sizeof(W));
  new (w) W();
  new (w + 1) W();
  w->a.p = w[1].b.p = w[1].a.p = &c;
  end(w + 1);
  std::printf("%d\n", c);
  w->~W();
  std::printf("%d\n", c);
  std::free(w);
  void *m = std::malloc(sizeof(R));
  P *p = new (m) R();
  R *r = static_cast<R *>(p);
  r->a.p = r->b.p = r->c.p = &c;
  std::printf("%d\n", p->f());
  p->~P();
  std::printf("%d\n", c);
  std::free(m);
  Q q;
  q.a.p = &c;
  q.b.p = &c;
  Item<unsigned> i{5};
  const unsigned *u, *v;
  i.get(&u);
  i.get2(&v);
  std::printf("%u %u %u\n", *u, *v, *i.ptr());
  Item<W> j;
  const W *k;
  j.get(&k);
  std::printf("%d\n", k->x);
}
