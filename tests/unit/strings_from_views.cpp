// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Containers that construct strings from views.
#include <cstdint>
#include <cstdio>
#include <map>
#include <string>
#include <string_view>
#include <unordered_map>
#include <utility>
#include <vector>
int main() {
  std::string_view name = "abc";
  const std::string_view cname = "cde";
  std::vector<double> g(3);
  std::pair<const std::string, int> p(name, 1);
  std::pair<std::string, std::uint32_t> q(cname, g.size());
  std::map<std::string, std::uint32_t, std::less<>> m;
  auto it = m.emplace(name, g.size()).first;
  m.emplace(std::string_view("x"), 2u);
  m.emplace(cname, 3);
  std::unordered_map<std::string, std::string> u;
  u.emplace(name, cname);
  u.emplace("lit", name);
  std::vector<std::string> v;
  v.emplace_back(name);
  v.emplace_back(cname);
  printf("%s %u %zu %s %s %s\n", it->first.c_str(), it->second, m.size(),
         u["abc"].c_str(), v[1].c_str(), (p.first + q.first).c_str());
}
