// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arrays of variable length in generic lambdas.
#include <cstdio>
#include <cstring>
template <class T> int g(T n) {
  const int m = n + 1;
  T a[m];
  memset(a, 0, sizeof(a));
  return sizeof(a) + sizeof a[0];
}
int main() {
  int n = 5;
  char b[n];
  memset(b, 'x', sizeof(b));
  printf("%zu %c\n", sizeof(b), b[4]);
  auto f = [](const auto &x) {
    const int len = x;
    char c[len];
    memset(c, 'y', sizeof(c));
    printf("%zu %c\n", sizeof(c), c[len - 1]);
  };
  f(7);
  auto h = [](int x) {
    short c[x];
    memset(c, 0, sizeof(c));
    printf("%zu %d\n", sizeof(c), c[x - 1]);
  };
  h(6);
  printf("%d\n", g(3));
}
auto global = [](int x) {
  char c[x];
  memset(c, 'z', sizeof(c));
  printf("%zu %c\n", sizeof(c), c[x - 1]);
};
struct Last {
  ~Last() { global(9); }
} last;
