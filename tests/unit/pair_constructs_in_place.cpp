// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <utility>
struct Self {
  Self *me;
  int v;
  Self(int v) : me(this), v(v) {}
  Self(const Self &o) : me(this), v(o.v) {}
  ~Self() {}
  bool ok() const { return me == this; }
};
int main() {
  std::map<int, Self> m;
  m.emplace(1, 5);
  printf("%d\n", m.begin()->second.ok());
  m.insert({2, Self(3)});
  printf("%d\n", m.at(2).ok());
  m.insert(std::make_pair(3, Self(3)));
  printf("%d\n", m.at(3).ok());
  m.try_emplace(4, 5);
  printf("%d\n", m.at(4).ok());
  std::pair<int, Self> p(1, 5);
  printf("%d\n", p.second.ok());
  std::pair<int, Self> q(p);
  printf("%d\n", q.second.ok());
  std::pair<int, Self> r(1, p.second);
  printf("%d\n", r.second.ok());
  auto s = std::make_pair(2, Self(3));
  printf("%d\n", s.second.ok());
}
