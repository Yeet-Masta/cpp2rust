// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <string>
#include <utility>
#include <vector>
void y(std::pair<int, const char *> p) { printf("%d %s\n", p.first, p.second); }
void z(const std::pair<int, const char *> &p) {
  printf("%d %s\n", p.first, p.second);
}
struct S {
  const char *n;
  void m(std::pair<int, const char *> p) { y(p); }
};
int main() {
  int n = 1;
  const char *q = "q";
  y({n, "t"});
  y({2, "u"});
  y({2, q});
  z({n, "v"});
  S s{"n"};
  s.m({n, s.n});
  s.m({n, "lit"});
  std::pair<int, const char *> a(n, "w"), b{n, "xx"};
  a = {3, "yy"};
  y(a);
  y(b);
  y(std::pair<int, const char *>(n, "ctor"));
  y(std::make_pair(n, "made"));
  std::vector<std::pair<int, const char *>> v{{n, "a"}, {2, "bc"}};
  v.push_back({n, "pb"});
  v.emplace_back(n, "eb");
  for (auto &e : v)
    y(e);
  std::map<int, const char *> m{{n, "m"}};
  m.insert({2, "ins"});
  m.emplace(3, "emp");
  for (auto &e : m)
    printf("%d %s\n", e.first, e.second);
}
