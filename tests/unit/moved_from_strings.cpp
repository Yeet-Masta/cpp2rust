// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <map>
#include <optional>
#include <string>
#include <utility>
#include <vector>
template <class T> T take(T &x) { return std::move(x); }
struct S {
  std::string a;
  int n;
};
int main() {
  std::string a = "aa";
  auto b = std::move(a);
  std::cout << a.size() << a.empty();
  a += "x";
  std::cout << a << '\n';
  std::string c = "ccccccccccccccccccccccccccc";
  auto d = take(c);
  std::cout << c.size() << '\n';
  c.push_back('q');
  std::cout << c << c.size() << '\n';
  std::vector<std::string> v;
  std::string e = "e";
  v.push_back(std::move(e));
  std::cout << e.size() << e << '\n';
  e = "z";
  v.emplace_back(std::move(e));
  std::cout << e.size() << '\n';
  S s{"ss", 1};
  S t = std::move(s);
  std::cout << s.a.size() << s.a << "|" << '\n';
  s.a.append("w");
  std::cout << s.a.length() << s.a << '\n';
  std::pair<std::string, int> p{"pp", 1};
  auto q = std::move(p);
  std::cout << p.first.size() << '\n';
  std::optional<std::string> o = "oo";
  auto r = std::move(o);
  std::cout << o->size() << '\n';
  std::string f = "f";
  std::string g = "g";
  g = std::move(f);
  std::cout << f.size() << (f == "") << f.c_str() << '\n';
  f.insert(0, "k");
  std::cout << f << '\n';
  std::map<std::string, std::string> m;
  std::string h = "h";
  m["a"] = std::move(h);
  std::cout << h.size() << '\n';
  for (char ch : h)
    std::cout << ch;
  h.resize(2, 'r');
  std::cout << h << '\n';
  std::string x = v[0];
  auto y = std::exchange(v[0], "ex");
  std::cout << x << y << v[0] << v[0].size() << '\n';
  std::swap(v[0], v[1]);
  std::cout << v[0] << v[1] << '\n';
}
