// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The array that a structured binding copies is evaluated once.

#include <cstdio>
#include <string>

static int n = 0;
static int arr[3] = {1, 2, 3};
static std::string strs[2] = {"a", "b"};
static int (&get())[3] {
  ++n;
  return arr;
}
static std::string (&gs())[2] {
  ++n;
  return strs;
}
struct W {
  int v[3];
  std::string s[2];
  W() : v{4, 5, 6}, s{"p", "q"} {}
};
static W &gw() {
  static W w;
  ++n;
  return w;
}
static int k = 0;
static int m[2][2] = {{1, 2}, {3, 4}};
int main() {
  auto [a, b, c] = get();
  printf("%d %d\n", a + b + c, n);
  auto [s, t] = gs();
  printf("%s%s %d\n", s.c_str(), t.c_str(), n);
  s = "z";
  printf("%s\n", strs[0].c_str());
  auto [x, y, z] = gw().v;
  printf("%d %d\n", x + y + z, n);
  auto [u, v] = gw().s;
  printf("%s%s %d\n", u.c_str(), v.c_str(), n);
  auto [q, r] = m[k++];
  printf("%d %d %d\n", q, r, k);
  auto l = [arr2 = 1, w = gw()] { return w.v[0] + arr2; };
  printf("%d %d\n", l(), n);
}
