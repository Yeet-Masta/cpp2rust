// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <deque>
#include <list>
#include <map>
#include <set>
#include <string>
#include <unordered_map>
#include <utility>
#include <vector>
struct S {
  std::map<int, std::string> m;
  std::set<int> s;
  std::list<int> l;
  std::unordered_map<int, int> u;
  std::vector<int> v;
  std::pair<int, std::string> p;
};
int main() {
  S a, b;
  a.m[1] = "x";
  a.s.insert(2);
  a.l.push_back(3);
  a.u[4] = 5;
  a.v.push_back(6);
  a.p = {7, "y"};
  std::swap(a, b);
  printf("%zu %zu %zu %zu %zu %d %s\n", b.m.size(), b.s.size(), b.l.size(),
         b.u.size(), b.v.size(), b.p.first, b.p.second.c_str());
  a = std::move(b);
  printf("%zu %zu %s\n", a.m.size(), a.s.size(), a.m[1].c_str());
  std::multimap<int, int> x{{1, 2}, {1, 3}}, y;
  std::swap(x, y);
  printf("%zu %zu\n", x.size(), y.size());
  std::multiset<int> t{1, 1}, w;
  swap(t, w);
  printf("%zu\n", w.size());
  std::set<int> c{1}, d;
  std::swap(c, d);
  printf("%zu\n", d.size());
  std::map<int, int, std::greater<int>> e{{1, 2}, {3, 4}}, f;
  std::swap(e, f);
  printf("%d\n", f.begin()->first);
  int i = 0;
  int &r = ++i;
  r = 9;
  printf("%d\n", i);
  std::vector<int> v{3, 2, 1};
  int k = 1;
  v.push_back(++k);
  v.insert(v.begin(), --k);
  printf("%d %d %d\n", v.back(), v[0], k);
  std::pair<std::map<int, int>, int> pm;
  pm.first[3] = 4;
  auto pn = pm;
  std::swap(pm, pn);
  printf("%zu\n", pn.first.size());
}
