// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The parameters of an inherited constructor are those of the constructor of
// the base.

#include <cstdio>
#include <string>
#include <utility>
struct M {
  std::string s;
  int moves = 0;
  M(const char *c) : s(c) {}
  M(M &&o) : s(std::move(o.s)), moves(o.moves + 1) {}
  M(const M &o) : s(o.s), moves(o.moves + 100) {}
};
struct B {
  std::string s;
  int m;
  B(M x) : s(x.s), m(x.moves) {}
  B(int a, M y) : s(y.s), m(y.moves + a) {}
};
struct D : B {
  using B::B;
  int e = 5;
};
struct Swap {
  int a, b;
};
void sw(int &x, int &y) {
  int t = x;
  x = y;
  y = t;
}
void acc(Swap &p, int &q) {
  p.a += q;
  p.a += q;
}
struct T {
  int n;
  T(int n) : n(n) { std::printf("T%d ", n); }
  ~T() { std::printf("~T%d ", n); }
  T *me() { return this; }
};
int go(int k) {
  int i = 0;
again:
  T t(i);
  T *p = t.me();
  if (i++ < k)
    goto again;
  if (p != &t)
    std::printf("moved! ");
  if (i > 5)
    goto end;
  {
    T u(100);
    if (i == 2)
      goto end;
  }
end:
  std::printf("end\n");
  return i;
}
int main() {
  D d("x");
  std::printf("%s %d %d\n", d.s.c_str(), d.m, d.e);
  D f(10, M("y"));
  std::printf("%s %d\n", f.s.c_str(), f.m);
  int x = 4;
  sw(x, x);
  Swap s{2, 3};
  acc(s, s.a);
  std::printf("%d %d\n", x, s.a);
  go(1);
  go(2);
  return 0;
}
