// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to arrays that references refer to.

#include <cstdio>
#include <memory>

template <class T> T *adr(T &x) { return &x; }
template <class T> T *adr2(T &x) { return __builtin_addressof(x); }
template <class T> const T *adr3(const T &x) { return std::addressof(x); }
int arr[3] = {1, 2, 3};
int g[2][3] = {{1, 2, 3}, {4, 5, 6}};
int main() {
  int (*p)[3] = adr(arr);
  (*p)[1] = 7;
  int (*q)[3] = adr2(arr);
  (*q)[2] = 8;
  printf("%d %d %d\n", arr[1], arr[2], p == q);
  int (*r)[3] = adr2(g[1]);
  --r;
  printf("%d %zu\n", (*r)[0], sizeof(*r));
  const int (*s)[3] = adr3(g[1]);
  printf("%d\n", (*s)[2]);
  int loc[3] = {4, 5, 6};
  int (*t)[3] = std::addressof(loc);
  (*t)[0] = 1;
  printf("%d\n", loc[0]);
  printf("%d\n", adr2(loc) == adr(loc));
}
