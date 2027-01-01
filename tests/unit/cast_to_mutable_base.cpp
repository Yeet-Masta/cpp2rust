// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Casts of a const object to a reference to its base.

#include <cstdio>
#include <utility>
template <class T> struct B {
  T v = 1;
  B() {}
  B(const B &o) : v(o.v + 1) {}
  B(B &&o) noexcept : B() { std::swap(v, o.v); }
};
struct D : B<int> {
  using base = B<int>;
  D() : base() {}
  D(const D &o) : base((base &)o) {}
  D(D &&o) noexcept : base(std::move((base &)o)) {}
};
int get(B<int> &b) { return b.v; }
int main() {
  D d;
  d.v = 5;
  const D c(d);
  D e(std::move(d));
  std::printf("%d %d %d\n", c.v, e.v, d.v);
  std::printf("%d\n", get((B<int> &)c));
  ((B<int> &)e).v = 3;
  std::printf("%d\n", e.v);
}
