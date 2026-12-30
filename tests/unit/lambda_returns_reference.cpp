// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <functional>
#include <vector>
int main() {
  std::vector<int> v{1, 2};
  int n = 5;
  auto f = [&](int i) -> int & { return v[i]; };
  auto g = [&]() -> const std::vector<int> & { return v; };
  auto &&a = f(1);
  a = 7;
  int &b = f(0);
  b = 9;
  auto &c = [&]() -> int & { return n; }();
  c++;
  f(1)++;
  int d = f(1);
  printf("%d %d %d %d %zu\n", v[0], v[1], n, d, g().size());
  const auto &w = g();
  printf("%d\n", w[0]);
  int *p = &f(0);
  printf("%d\n", *p);
  f(0) = 3;
  printf("%d\n", w[0]);
  for (int x : g())
    printf("%d ", x);
  const auto h = [](int x) { return x + 1; };
  auto r = std::cref(h);
  printf("%d\n", r(3));
  std::reference_wrapper<const int> k = std::cref(n);
  printf("%d\n", k.get());
}
