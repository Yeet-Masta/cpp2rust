// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <map>
#include <set>
#include <string>
#include <utility>
#include <vector>
int main() {
  std::map<std::vector<int>, std::string> m{{{1, 2}, "a"}, {{3}, "b"}};
  std::vector<std::pair<std::vector<int>, std::string>> v(m.begin(), m.end());
  std::cout << v.size() << v[0].first.size() << v[1].second << '\n';
  std::vector<int> a{1};
  std::pair<std::vector<int>, int> p(a, 2);
  std::vector<std::vector<int>> vv(2, a);
  vv.push_back(a);
  vv.emplace_back(a);
  vv.emplace_back(vv[0]);
  std::vector<std::vector<int>> w(vv.begin(), vv.end());
  w.insert(w.end(), vv.begin(), vv.end());
  w.assign(vv.begin(), vv.end());
  std::cout << p.first.size() << w.size() << '\n';
  std::string s = "s";
  std::vector<std::string> x;
  x.emplace_back(s);
  const std::string cs = "cs";
  x.emplace_back(std::move(cs));
  x.emplace_back(3, 'q');
  x.emplace_back("lit");
  x.emplace_back();
  std::set<std::string> t(x.begin(), x.end());
  x.assign(t.begin(), t.end());
  x.insert(x.begin(), t.begin(), t.end());
  for (auto &e : x)
    std::cout << e << ',';
  std::cout << cs << '\n';
  std::vector<std::set<std::string>> z;
  z.emplace_back(t);
  z.emplace_back(x.begin(), x.end());
  z.push_back({"i"});
  std::cout << z[1].size() << z[2].count("i") << '\n';
  std::vector<std::pair<std::string, std::vector<int>>> y;
  y.emplace_back("k", std::vector<int>{1, 2});
  y.push_back({"l", {3}});
  y.emplace_back(s, a);
  for (auto &[k, l] : y)
    std::cout << k << l.size();
  std::cout << '\n';
}
