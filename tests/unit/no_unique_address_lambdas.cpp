// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
template <class F, class G> struct Two {
  [[no_unique_address]] F f;
  [[no_unique_address]] G g;
  int n;
  F &getf() { return f; }
  G &getg() { return g; }
};
template <class F> struct Box {
  [[no_unique_address]] F f;
  F *ptr() { return &f; }
};
template <class F, class G> struct Boxes {
  [[no_unique_address]] Box<F> f;
  [[no_unique_address]] Box<G> g;
};
int main() {
  auto a = [](int x) { return x + 1; };
  auto b = [](int x) { return x * 10; };
  Two<decltype(a), decltype(b)> t{a, b, 3};
  printf("%d %d\n", t.getf()(2), t.getg()(2));
  auto &r = t.g;
  auto *p = &t.f;
  printf("%d %d %d\n", r(5), (*p)(5), t.f(1));
  Two<decltype(a), decltype(b)> v[2] = {{a, b, 3}, {a, b, 4}};
  printf("%d %d\n", v[1].getf()(2), v[1].getg()(2));
  Boxes<decltype(a), decltype(b)> x{{a}, {b}};
  auto *q = x.g.ptr();
  printf("%d %d\n", (*x.f.ptr())(7), (*q)(7));
  printf("%d\n", q == x.g.ptr());
}
