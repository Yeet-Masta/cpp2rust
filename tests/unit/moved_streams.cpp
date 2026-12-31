// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <sstream>
#include <string>
#include <utility>
#include <vector>
struct Log {
  std::ostringstream os;
  int n = 0;
};
struct Src {
  std::istringstream in;
  explicit Src(const std::string &s) : in(s) {}
  int next() {
    int x = -1;
    in >> x;
    return x;
  }
};
int main() {
  std::stringstream s("1 2");
  int x;
  s >> x;
  s = std::stringstream("7 8");
  s >> x;
  std::cout << x;
  std::stringstream t;
  t << "tt";
  std::swap(s, t);
  std::cout << s.str();
  t >> x;
  std::cout << x;
  s.swap(t);
  s = std::stringstream();
  s << "new";
  std::cout << s.str() << '\n';
  Log a, b;
  a.os << "abc" << 1;
  a.n = 3;
  b = std::move(a);
  b.os << "+";
  std::cout << b.os.str() << b.n << '\n';
  Log c(std::move(b));
  std::cout << c.os.str() << '\n';
  std::swap(a, c);
  std::cout << a.os.str() << c.os.str() << '\n';
  std::vector<Src> v;
  v.emplace_back("4 5");
  v.emplace_back("6");
  v.push_back(Src("9 10"));
  for (auto &e : v)
    std::cout << e.next() << ' ';
  v.erase(v.begin());
  std::cout << v[0].next() << v[1].next() << '\n';
  std::istringstream i1("a b"), i2;
  i2 = std::move(i1);
  std::string w;
  i2 >> w;
  std::cout << w;
  i2 = std::istringstream("zz");
  i2 >> w;
  std::cout << w << i2.eof() << '\n';
}
