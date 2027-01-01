// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The empty bases of an object take no space.

// The layout of empty bases
#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <utility>
template <int N> struct Wrap {
  int *data() const { return *(((int **)(void *)this) - N); }
  bool none() const { return !data(); }
};
template <int N> struct Lazy : Wrap<N> {
  mutable int *p;
  int *get() const {
    if (!p)
      p = this->none() ? nullptr : this->data();
    return p;
  }
};
struct Face {
  int *d;
  Lazy<1> a;
  Lazy<2> b;
  Lazy<3> c;
};
struct E1 {
  int one() const { return 1; }
  bool operator==(const E1 &) const { return true; }
};
struct E2 {
  E2() {}
  E2(const E2 &) { std::puts("copy E2"); }
  E2 &operator=(const E2 &) {
    std::puts("assign E2");
    return *this;
  }
  ~E2() { std::puts("~E2"); }
  int two() const { return 2; }
};
struct NoCopy {
  NoCopy() = default;
  NoCopy(const NoCopy &) = delete;
  NoCopy &operator=(const NoCopy &) = delete;
};
struct A {
  int a = 7;
  A() {}
  A(int v) : a(v) {}
};
struct D : A, E1 {
  int d = 8;
};
struct F : E1, E2 {
  int f = 9;
  F() {}
  F(int v) : f(v) {}
  F(const F &o) : E1(o), E2(o), f(o.f) {}
  F &operator=(const F &o) {
    E1::operator=(o);
    E2::operator=(o);
    return *this;
  }
};
struct G : D, NoCopy {
  char g = 1;
  G() : NoCopy() {}
};
struct H : E1 {
  E1 m;
  char h = 2;
};
struct I : E1, E2 {};
struct J : I {
  short j = 5;
  J() : I() {}
};
template <class T> struct Crtp {
  const T &self() const { return static_cast<const T &>(*this); }
  T &self() { return static_cast<T &>(*this); }
  int twice() const { return 2 * self().value(); }
};
struct K : Crtp<K> {
  long v = 21;
  int value() const { return v; }
};
struct Del {
  void operator()(int *p) const { std::free(p); }
};
template <class T, class Dl> struct Uniq : private Dl {
  T *p;
  Uniq(T *p) : p(p) {}
  ~Uniq() { (*this)(p); }
  void set(T v) { *p = v; }
  Dl &del() { return *this; }
};
struct Vir : E1 {
  int k = 3;
  virtual int f() { return k + one(); }
  virtual ~Vir() {}
};
struct Vir2 : E2, Vir {
  int f() override { return two() * k; }
};
static const E1 &as_e1(const D &d) { return d; }
int main() {
  int x = 5;
  Face f{&x, {}, {}, {}};
  f.a.p = nullptr;
  std::printf("%d %d %d\n", f.a.get() == &x, *f.a.get(), (int)sizeof(Face));
  f.b.p = nullptr;
  f.a.p = &x;
  f.c.p = f.b.p;
  std::printf("%d %d\n", f.c.get() == &x, f.b.get() == &x);
  std::printf("%zu %zu %zu %zu %zu %zu %zu\n", sizeof(D), sizeof(F), sizeof(G),
              sizeof(H), sizeof(I), sizeof(J), sizeof(K));
  std::printf("%zu %zu %zu %zu\n", sizeof(E1), sizeof(E1[3]),
              sizeof(Uniq<int, Del>), alignof(J));
  D d;
  D d2 = d;
  d2.a = 4;
  d2.d = 3;
  as_e1(d2) == d;
  static_cast<E1 &>(d) = d2;
  std::printf("%d %d %d\n", d.a, d.d, d.one());
  d = d2;
  std::printf("%d %d\n", d.a, d.d);
  const E1 *ep = &d2;
  std::printf("%d\n", static_cast<const D *>(ep)->d);
  std::swap(d, d2);
  {
    F g(3), h(4);
    g = h;
    std::printf("%d\n", g.f);
    F i(h);
    static_cast<E1 &>(i) = E1();
    std::printf("%d %d\n", i.f, i.two());
    F arr[2] = {F(1), F(2)};
    std::printf("%d\n", arr[1].f);
  }
  G g;
  std::printf("%d %d %d\n", g.a, g.d, g.g);
  H h, h2 = h;
  h2.m = h.m;
  std::printf("%d\n", h2.h);
  J j;
  J k = j;
  k = j;
  std::printf("%d %d\n", k.j, k.two());
  K q;
  std::printf("%d %ld\n", q.twice(), q.self().v);
  {
    Uniq<int, Del> u((int *)std::malloc(4));
    u.set(6);
    u.del() = Del();
    std::printf("%d\n", *u.p);
  }
  Vir *v = new Vir2;
  std::printf("%d\n", v->f());
  delete v;
  E1 e, e2 = e;
  e = e2;
  std::printf("%d\n", e.one());
}
