// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Parentheses that make no difference.
#include <cstdio>
#include <tuple>
struct P {
  int a, b;
};
bool operator==(P x, P y) { return x.a == y.a && x.b == y.b; }
int two(int a, int b) { return (a - b); }
int main() {
  int x = (1 + 2) * 3, y = ((x) + (4)), z;
  z = (x = (y + 1), (x - y));
  if ((P{x, y} == P{14, 13}))
    std::printf("equal\n");
  while ((x > 10))
    (x--);
  for (int i = (0); (i < 2); (i)++)
    std::printf("%d\n", ((i) ? (x + i) : (y - i)));
  auto t = std::make_tuple((x), (y + z));
  std::printf("%d %d\n", std::get<0>(t), (std::get<1>(t)));
  int v[(2 + 1)] = {(1), (2 << 1), (-3)};
  std::printf("%d %d\n", v[(1)], two((v[(0)]), (v[(2)])));
  auto f = [&](int k) { return ((k) < (x)) ? (k) : (x); };
  std::printf("%d %d\n", (f)(3), (f)((30)));
  const char *s = "((\")";
  char q = '(';
  std::printf("%s%c %c\n", (s), (q), ')');
  switch ((x)) {
  case (10):
    std::printf("ten\n");
  }
  y += (x ? (z) : (1));
  std::printf("%d\n", (y));
  return (0);
}
