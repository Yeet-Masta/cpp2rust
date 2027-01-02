// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Classes derived from containers.
#include <iostream>
#include <string>
#include <vector>
struct S : std::string {
  using std::string::string;
  int extra = 3;
};
struct V : std::vector<int> {
  V() : std::vector<int>{1, 2, 3} {}
};
int main() {
  S s("hello");
  s[0] = 'J';
  const S &c = s;
  std::cout << s[0] << c[1] << s.size() << s << '\n';
  V v;
  v[1] = 7;
  std::cout << v[1] << v.back() << v.size() << '\n';
  for (int x : v)
    std::cout << x;
  std::cout << '\n';
  S t = s;
  t += "!";
  std::cout << (t == s) << t.substr(1) << t.extra << '\n';
  V *p = &v;
  (*p)[0] = 9;
  std::cout << (*p)[0] << '\n';
}
