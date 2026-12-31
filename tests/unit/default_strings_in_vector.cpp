// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
#include <vector>
int main() {
  std::vector<std::string> v(3);
  v[1] = "k";
  v.resize(5);
  std::cout << v.size() << v[1] << v[4].empty() << '\n';
  std::vector<std::vector<std::string>> g(2, std::vector<std::string>(2));
  g[1][1] += 'c';
  std::cout << g[1][1] << g[0][1].size() << '\n';
}
struct S0 {
  std::string a;
  int b;
};
struct S1 {
  std::vector<int> v;
  S1() { v.push_back(7); }
};
static int f0() {
  std::vector<std::vector<int>> x(3);
  x[2].push_back(4);
  x.resize(4);
  std::vector<S0> s(2);
  s.resize(3);
  s[2].a = "q";
  std::vector<S1> t(2);
  t.resize(3);
  std::vector<std::pair<std::string, int>> p(2);
  p.resize(3);
  p[2].first += "w";
  std::vector<std::wstring> w(2);
  w[1] += L'x';
  std::cout << x[2][0] << x.size() << s[2].a << s[1].a.size() << s[1].b
            << t[2].v[0] << p[2].first << w[1].size() << '\n';
  return 0;
}
int g0 = f0();
