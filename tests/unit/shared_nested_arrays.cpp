// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Shared and unique pointers to arrays of arrays.
#include <cstdio>
#include <memory>
int main() {
  auto a = std::make_shared<int[3][4]>();
  a[2][3] = 7;
  a[0][1] = 5;
  auto b = std::make_shared<int[][5]>(6);
  b[5][4] = 9;
  auto c = std::make_shared<int[][2]>(3, {1, 2});
  auto d = std::make_shared<int[2][2]>({3, 4});
  printf("%d %d %d %d %d %d\n", a[2][3], a[0][1], a[1][1], b[5][4], b[0][0],
         c[2][1] * 10 + d[1][0]);
  std::shared_ptr<int[3][4]> e = a;
  e[2][0] = 1;
  printf("%d %ld\n", a[2][0], e.use_count());
  auto f = std::make_shared_for_overwrite<int[][5]>(2);
  f[1][4] = 3;
  printf("%d\n", f[1][4]);
  auto g = std::make_shared<std::shared_ptr<int>[2][2]>();
  g[1][0] = std::make_shared<int>(12);
  std::weak_ptr<int> w = g[1][0];
  printf("%d %d\n", *g[1][0], w.expired());
  g.reset();
  printf("%d\n", w.expired());
  auto u = std::make_unique<int[][3]>(2);
  u[1][2] = 8;
  printf("%d %d\n", u[1][2], u[0][0]);
}
