// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Assignments through constant pairs and tuples.
#include <cstdio>
#include <string>
#include <tuple>
#include <utility>
#include <vector>
// assignments through const pairs and tuples of references
struct Proxy {
  int *p;
  const Proxy &operator=(int v) const {
    *p = v;
    return *this;
  }
};
int main() {
  int a = 1, b = 2;
  const std::pair<int &, int &> r(a, b);
  r = std::pair<int, int>(5, 6);
  printf("%d %d\n", a, b);
  int c = 7, d = 8;
  const std::pair<int &, int &> q(c, d);
  r = q;
  printf("%d %d\n", a, b);
  const std::tuple<int &, int &> t(a, b);
  t = std::tuple<int, int>(9, 10);
  printf("%d %d\n", a, b);
  const std::pair<Proxy, Proxy> s(Proxy{&a}, Proxy{&b});
  s = std::pair<int, int>(11, 12);
  printf("%d %d\n", a, b);
  q.swap(r);
  printf("%d %d %d %d\n", a, b, c, d);
}
