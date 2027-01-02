// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Labels of statement expressions that hide others of the same name.

#include <cstdio>
template <class T> int f() {
  int j = 0, k = 0, i = 0;
l:
  if (j)
    return i * 10 + k;
  ({
    __label__ l;
    k = 0;
  l:
    if (++k <= 2)
      goto l;
    ++i;
  });
  if (i > 3)
    return -1;
  j = 1;
  goto l;
}
int g(int n) {
  int s = 0;
  for (int q = 0; q < n; ++q) {
    s += ({
      __label__ out;
      int r = 0;
      for (int i = 0; i < 5; ++i)
        for (int j = 0; j < 5; ++j)
          if (i * j == q) {
            r = i + j;
            goto out;
          }
    out:
      r;
    });
  }
out:
  if (s < 20) {
    s += 7;
    goto out;
  }
  return s;
}
int main() { printf("%d %d %d\n", f<int>(), g(3), g(9)); }
