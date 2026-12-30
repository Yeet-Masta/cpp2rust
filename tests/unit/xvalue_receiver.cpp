// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <utility>
struct O {
  int v;
  O(int v) : v(v) {}
  O(const O &o) : v(o.v + 1) {}
};
struct R {
  int &p;
  R(int &p) : p(p) {}
  R(const R &) = delete;
  ~R() { p++; }
  operator O() { return O(p); }
};
struct S {
  int p[3];
  S(int x) : p{x} {}
  S(const S &) = delete;
  operator int() const { return p[0]; }
  int get() && { return p[0]++; }
  int &ref() { return p[0]; }
};
O f(int x) {
  R r(x);
  return r;
}
int g(int x) {
  S r(x);
  return r;
}
int main() {
  printf("%d %d\n", f(4).v, g(5));
  S s(7);
  int a = static_cast<S &&>(s).get();
  a += std::move(s).get();
  static_cast<S &&>(s).ref() += 10;
  printf("%d %d\n", a, s.p[0]);
}
