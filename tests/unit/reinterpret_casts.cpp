// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdint>
#include <cstdio>
struct P {
  int x, y;
};
struct Q {
  int v[2];
};
typedef int (*Fn)(int);
static int inc(int a) { return a + 1; }
int main() {
  P ps[2] = {{1, 2}, {3, 4}};
  int grid[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int *i = reinterpret_cast<int *>(ps);
  std::printf("%d\n", i[3]);
  int *g = reinterpret_cast<int *>(&grid);
  std::printf("%d\n", g[1]);
  int *h = reinterpret_cast<int *>(grid);
  std::printf("%d\n", h[2]);
  auto *row = reinterpret_cast<int (*)[3]>(&grid[1][0]);
  std::printf("%d\n", (*row)[1]);
  Q *q = reinterpret_cast<Q *>(&ps[1]);
  q->v[1] = 9;
  std::printf("%d\n", ps[1].y);
  void *f = reinterpret_cast<void *>(inc);
  std::printf("%d\n", reinterpret_cast<Fn>(f)(4));
  const void *n =
      reinterpret_cast<const void *>(static_cast<const char *>(nullptr));
  std::printf("%d\n", n == nullptr);
  void **pp = reinterpret_cast<void **>(&i);
  std::printf("%d\n", *pp == (void *)ps);
  std::uintptr_t u = reinterpret_cast<std::uintptr_t>(i);
  std::printf("%d\n", *reinterpret_cast<int *>(u + 4));
  const unsigned char *b = reinterpret_cast<const unsigned char *>(&ps[0].y);
  std::printf("%d\n", b[0]);
  void *self = reinterpret_cast<void *>(f);
  std::printf("%d\n", self == f);
}
