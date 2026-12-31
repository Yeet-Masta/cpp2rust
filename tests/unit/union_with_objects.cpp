// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <new>
#include <string>
#include <vector>
union Num {
  int i;
  float f;
  unsigned char b[4];
  Num() : i(7) {}
  Num(float x) : f(x) {}
  explicit Num(int a, int b) : i(a + b) {}
  int twice() const { return i * 2; }
  void set(int v) { i = v; }
  static Num make() { return Num(1, 2); }
  Num &operator+=(int d) {
    i += d;
    return *this;
  }
  bool operator==(const Num &o) const { return i == o.i; }
};
struct P {
  int x;
  std::string n;
  P(int x, std::string n) : x(x), n(n) { std::cout << "P" << x; }
  ~P() { std::cout << "~P" << x; }
  int len() const { return x + n.size(); }
};
union Cell {
  int e;
  P p;
  std::vector<int> v;
  Cell() : e(0) {}
  Cell(int x, const char *s) : p(x, s) {}
  ~Cell() {}
};
struct Opt {
  bool has = false;
  union {
    P val;
    char none;
  };
  Opt() : none(0) {}
  Opt(int x) : has(true), val(x, "opt") {}
  ~Opt() {
    if (has)
      val.~P();
  }
  P *operator->() { return &val; }
  const P &operator*() const { return val; }
};
union Arr {
  std::string s[2];
  int z;
  Arr() : z(1) {}
  ~Arr() {}
};
int main() {
  Num a, b(1.5f), c(3, 4);
  std::cout << a.i << b.f << c.i << c.twice() << (a == c) << '\n';
  c.set(5);
  c += 6;
  std::cout << c.i << Num::make().i << int(b.b[3]) << '\n';
  Num d = c;
  d.set(1);
  std::cout << c.i << d.i << '\n';
  {
    Cell x;
    x.e = 4;
    std::cout << x.e;
    new (&x.p) P(2, "two");
    std::cout << x.p.len() << x.p.n;
    x.p.n += "!";
    std::cout << x.p.n;
    x.p.~P();
    new (&x.v) std::vector<int>{1, 2, 3};
    x.v.push_back(4);
    std::cout << x.v.size() << x.v.back();
    x.v.~vector();
    std::cout << '\n';
    Cell y(9, "nine");
    P *q = &y.p;
    std::cout << q->n << q->x;
    q->~P();
    std::cout << '\n';
  }
  {
    Opt o, r(5);
    std::cout << o.has << r->n << (*r).len();
    r->n = "changed";
    std::cout << (*r).n;
  }
  std::cout << '\n';
  Arr w;
  std::cout << w.z;
  new (&w.s[0]) std::string("a");
  new (&w.s[1]) std::string("bc");
  std::cout << w.s[0] << w.s[1].size() << '\n';
  using S = std::string;
  w.s[0].~S();
  w.s[1].~S();
}
