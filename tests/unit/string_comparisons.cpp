// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <iostream>
#include <map>
#include <set>
#include <string>
#include <utility>
#include <vector>
int main() {
  std::vector<std::string> v{"zeta", "\xc3\xa9t\xc3\xa9", "alpha", "a", "",
                             "a\x01"};
  std::sort(v.begin(), v.end());
  for (auto &s : v)
    std::cout << s.size() << ' ';
  std::cout << (*std::max_element(v.begin(), v.end())).size() << (v[1] < v[2])
            << std::min(v[0], v[5]).size() << std::max(v[3], v[5]).size()
            << '\n';
  std::set<std::string> s(v.begin(), v.end());
  std::cout << s.rbegin()->size() << '\n';
  std::pair<std::string, int> a{"\xff", 1}, b{"a", 2};
  std::cout << (a < b) << (a > b) << '\n';
  std::string e("a\0b", 3), f("a");
  std::cout << (e < f) << (f < e) << std::max(e, f).size()
            << (std::vector<std::string>{e} < std::vector<std::string>{f})
            << '\n';
}
