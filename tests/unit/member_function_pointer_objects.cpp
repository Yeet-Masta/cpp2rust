// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to member functions that return objects.

#include <cstdio>
#include <string>
#include <utility>
struct N {
  int v;
  char *p;
  N(int v) : v(v), p(new char[4]) { p[0] = 'a' + v; }
  N(const N &o) : N(o.v) {}
  ~N() { delete[] p; }
};
struct Base {
  int k = 1;
  N make(int a, const N &o) const { return N(k + a + o.v); }
  virtual N vmake(N o) { return N(o.v + 1); }
  std::string text(int n) { return std::string(n, 'x'); }
  N next() && { return N(k + 9); }
  virtual ~Base() {}
};
struct Other {
  long pad = 5;
  virtual ~Other() {}
};
struct Derived : Other, Base {
  N vmake(N o) override { return N(o.v + 2); }
  N own() { return N(3); }
};
template <class F, class T, class... A> auto invoke(F f, T &&t, A &&...a) {
  return (std::forward<T>(t).*f)(std::forward<A>(a)...);
}
typedef N (Base::*Make)(int, const N &) const;
typedef N (Base::*VMake)(N);
int main() {
  Base b;
  Derived d;
  d.k = 4;
  Make m = &Base::make;
  VMake v = &Base::vmake;
  N a = (b.*m)(2, N(3));
  N c = ((&d)->*m)(1, a);
  std::printf("%d %c %d\n", a.v, a.p[0], c.v);
  N e = (b.*v)(a), f = (d.*v)(a);
  std::printf("%d %d\n", e.v, f.v);
  N (Derived::*dm)(int, const N &) const = m;
  N g = (d.*dm)(1, N(0));
  std::printf("%d\n", g.v);
  std::printf("%d %s\n", invoke(&Derived::own, d).v,
              invoke(&Base::text, b, 3).c_str());
  std::printf("%d\n", invoke(&Base::next, Base()).v);
  struct {
    Make m;
    VMake v;
  } s{&Base::make, v};
  N h = (b.*s.m)(3, N((d.*s.v)(N(1)).v));
  std::printf("%d\n", h.v);
  Base *bp = &d;
  auto q = static_cast<N (Base::*)()>(&Derived::own);
  N i = (bp->*q)();
  std::printf("%d\n", i.v);
}
