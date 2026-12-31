// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
#include <utility>
#include <vector>
struct S {
  std::vector<int> k{1, 2};
  std::vector<std::string> v{"a", "b"};
};
std::pair<const int &, const std::string &> at(const S &s, int i) {
  return std::pair<const int &, const std::string &>(s.k[i], s.v[i]);
}
std::pair<const int &, std::string &> mut(S &s, int i) {
  return std::pair<const int &, std::string &>(s.k[i], s.v[i]);
}
int main() {
  S s;
  auto [a, b] = at(s, 0);
  std::cout << a << b << '\n';
  {
    const auto [k, v] = at(s, 1);
    std::cout << k << v << '\n';
  }
  auto [k, v] = mut(s, 1);
  v += "x";
  std::cout << k << s.v[1] << '\n';
  auto p = mut(s, 0);
  p.second = "q";
  std::cout << p.first << p.second << s.v[0] << '\n';
  std::pair<const int &, const std::string &> c = p;
  std::cout << c.first << c.second.size() << '\n';
  std::pair<int, std::string> copy = c;
  copy.second += "z";
  std::cout << copy.second << c.second << '\n';
}
