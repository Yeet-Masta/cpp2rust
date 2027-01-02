// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Copied and moved elements of arrays that calls give.

#include <cstdio>
#include <memory>
#include <string>
#include <vector>

struct T {
  std::string s;
  T(const char *c) : s(c) {}
  T(const T &o) : s(o.s + "'") {}
  T(T &&o) : s(std::move(o.s)) { s += "m"; }
};
struct G {
  T t[2][2] = {{"a", "b"}, {"c", "d"}};
  std::unique_ptr<int> u[2] = {std::make_unique<int>(1),
                               std::make_unique<int>(2)};
};
static int calls = 0;
static G &g() {
  static G x;
  ++calls;
  return x;
}
static G mk() {
  ++calls;
  return G();
}
int main() {
  auto [x, y] = g().t;
  printf("%s%s%s%s %d\n", x[0].s.c_str(), x[1].s.c_str(), y[0].s.c_str(),
         y[1].s.c_str(), calls);
  auto [p, q] = mk().u;
  printf("%d %d %d\n", *p, *q, calls);
  auto [a, b] = std::move(g().t);
  printf("%s%s%s%s %d\n", a[0].s.c_str(), a[1].s.c_str(), b[0].s.c_str(),
         b[1].s.c_str(), calls);
  std::vector<G> v(2);
  int i = 0;
  auto [e, f] = v[i++].t;
  printf("%s %s %d\n", e[1].s.c_str(), f[0].s.c_str(), i);
  auto [c1, c2] = mk().t;
  printf("%s %s %d\n", c1[1].s.c_str(), c2[0].s.c_str(), calls);
}
