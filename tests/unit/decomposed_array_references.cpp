// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Structured bindings of references to arrays that functions return.

#include <cstdio>

static int arr[4] = {1, 2, 3, 4};
static int (&get())[4] { return arr; }
struct H {
  int v[3] = {7, 8, 9};
  int (&ref())[3] { return v; }
  const int (&cref() const)[3] { return v; }
};
int main() {
  auto [a, b, c, d] = get();
  a = 9;
  printf("%d %d %d\n", a, arr[0], d);
  H h;
  auto [x, y, z] = h.ref();
  x = 1;
  auto [p, q, r] = h.cref();
  auto &[s, t, u] = h.ref();
  s = 5;
  printf("%d %d %d %d\n", h.v[0], p, z, u);
  auto [m, n, o] = H().ref();
  printf("%d\n", m + n + o);
  auto [i, j] = [&]() -> int (&)[2] {
    static int k[2] = {3, 4};
    return k;
  }();
  printf("%d %d\n", i, j);
  int (*w)[4] = &get();
  (*w)[1] = 20;
  auto e = *get();
  printf("%d %d\n", arr[1], e);
}
