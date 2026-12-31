// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Default member initializers of aggregates that use the other members.

#include <cstdio>
#include <string>
#include <vector>
struct P {
  int w, h;
  int area = w * h;
  std::string label = "p" + std::to_string(area);
  P *self = this;
  int twice() const { return area * 2; }
  int t = twice();
};
struct In {
  int a;
  int b = a + 1;
};
struct Out {
  int x;
  In in{x};
  In in2 = {.a = in.b};
  int s = in.b + in2.b;
};
struct L {
  int k;
  int (*f)(int) = [](int q) { return q; };
  int r = [this] { return k + 1; }();
};
P make(int n) { return {n, n + 1}; }
struct H {
  P p;
  H(int n) : p{n, 2} {}
  int n = p.area;
  Out o{n};
};
int sum(const Out &o) { return o.s; }
static Out g{5};
struct M {
  int z = 3;
  Out mk() { return Out{z}; }
};
int main() {
  P p{2, 3};
  std::printf("%d %s %d %d\n", p.area, p.label.c_str(), p.self == &p, p.t);
  auto q = make(4);
  std::printf("%d %s %d\n", q.area, q.label.c_str(), q.t);
  Out o{1};
  std::printf("%d %d %d %d\n", o.in.b, o.in2.a, o.in2.b, o.s);
  H h(5);
  std::printf("%d %d %d\n", h.n, h.o.x, h.o.s);
  std::printf("%d %d\n", sum({7}), sum(Out{.x = 8, .s = 1}));
  std::vector<P> v{{1, 2}, {3, 4}};
  v.push_back({5, 6});
  for (auto &e : v)
    std::printf("%s ", e.label.c_str());
  L l{4};
  std::printf("%d %d\n", l.r, l.f(2));
  std::printf("%d %d\n", g.s, M{}.mk().s);
  In arr[3] = {{1}, {2, 9}};
  std::printf("%d %d %d\n", arr[0].b, arr[1].b, arr[2].b);
  auto *np = new P{7, 8};
  std::printf("%d %d\n", np->area, np->self == np);
  delete np;
  In i;
  i = {41};
  std::printf("%d\n", i.b);
  return 0;
}
