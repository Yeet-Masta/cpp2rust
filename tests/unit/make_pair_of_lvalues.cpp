// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdint>
#include <cstdio>
#include <set>
#include <string>
#include <utility>
int main() {
  int a = 1;
  const int b = 2;
  std::string s = "x", t = "y";
  auto p = std::make_pair(a, b);
  auto q = std::make_pair(a, 2);
  auto r = std::make_pair(s, t);
  auto u = std::make_pair(s, std::move(t));
  std::set<std::pair<int, std::uint64_t>> set;
  std::uint64_t file = 5;
  set.insert(std::make_pair(a, file));
  set.insert(std::make_pair(a, file));
  std::printf("%d %d %s %s %s %zu %s\n", p.first + p.second, q.second,
              r.first.c_str(), r.second.c_str(), u.second.c_str(), set.size(),
              s.c_str());
}
