// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
template <class E> struct Expr {
  const E &self() const { return static_cast<const E &>(*this); }
};
struct V : Expr<V> {
  double x[2];
  V(double a, double b) : x{a, b} {}
  template <class E> V(const Expr<E> &e) {
    for (int i = 0; i < 2; ++i)
      x[i] = e.self().at(i);
  }
  double at(int i) const { return x[i]; }
};
template <class L, class R> struct Add : Expr<Add<L, R>> {
  const L &l;
  const R &r;
  Add(const L &l, const R &r) : l(l), r(r) {}
  double at(int i) const { return l.at(i) + r.at(i); }
};
template <class L, class R>
Add<L, R> operator+(const Expr<L> &l, const Expr<R> &r) {
  return {l.self(), r.self()};
}
int main() {
  V a{1, 2}, b{3, 4};
  V c = a + b;
  printf("%g %g\n", c.x[0], c.x[1]);
  V d = a + b + c;
  printf("%g %g\n", d.x[0], d.x[1]);
  V e(a + (b + c));
  printf("%g\n", e.at(1));
}
