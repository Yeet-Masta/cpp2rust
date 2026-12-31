// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Copies, moves and default construction of lambdas.

#include <cstdio>
#include <map>
#include <set>
#include <string>
#include <utility>
struct T {
  int v;
  T(int v) : v(v) {}
  T(const T &o) : v(o.v + 1) {}
  T(T &&o) : v(o.v + 100) { o.v = 0; }
  ~T() { printf("~%d ", v); }
};
int main() {
  auto cmp = [](int a, int b) { return a > b; };
  std::set<int, decltype(cmp)> s;
  s.insert(1);
  s.insert(3);
  s.insert(2);
  for (int i : s)
    printf("%d ", i);
  auto counter = [] {
    static int n = 0;
    return ++n;
  };
  decltype(counter) other;
  printf("%d %d %d\n", counter(), other(), counter());
  {
    T t(1);
    auto l = [t] { return t.v; };
    auto m = l;
    auto n = std::move(l);
    printf("%d %d %d\n", l(), m(), n());
  }
  printf("\n");
  int k = 0;
  auto mut = [k]() mutable { return ++k; };
  mut();
  auto c = mut;
  mut();
  printf("%d %d\n", mut(), c());
  auto generic = [](auto... xs) { return (0 + ... + xs); };
  printf("%d\n", generic(1, 2, 3) + generic());
  return 0;
}
