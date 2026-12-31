// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <iostream>
#include <list>
#include <string>
#include <string_view>
#include <vector>
struct P {
  int a;
  int b;
  friend bool operator==(const P &p, int x) { return p.a == x; }
  friend bool operator==(const P &p, const P &q) {
    return p.a == q.a && p.b == q.b;
  }
};
int main() {
  std::vector<std::string> v{"a", "b", "c"};
  std::cout << (std::find(v.begin(), v.end(), "b") - v.begin())
            << std::count(v.begin(), v.end(), "c") << '\n';
  std::list<std::string> l(v.begin(), v.end());
  std::cout << *std::find(l.begin(), l.end(), "c")
            << (std::find(l.begin(), l.end(), std::string_view("zz")) ==
                l.end())
            << '\n';
  const char *k = "b";
  std::cout << *std::find(v.begin(), v.end(), k) << '\n';
  std::vector<P> ps{{1, 2}, {3, 4}};
  std::cout << std::find(ps.begin(), ps.end(), 3)->b
            << (std::find(ps.begin(), ps.end(), P{3, 5}) == ps.end()) << '\n';
  std::vector<long> n{1, 2, 3};
  std::cout << (std::find(n.begin(), n.end(), 2) - n.begin())
            << (std::find(n.begin(), n.end(), 2.5) == n.end()) << '\n';
  const std::string arr[] = {"x", "y"};
  std::cout << (std::find(std::begin(arr), std::end(arr), "y") - arr) << '\n';
  char buf[] = "hello";
  std::cout << (std::find(buf, buf + 5, 'l') - buf) << '\n';
}
