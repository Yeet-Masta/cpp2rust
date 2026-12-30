// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <stdexcept>
#include <string>
struct T {
  int v;
  T(int v) : v(v) { printf("+%d ", v); }
  T(const T &o) : v(o.v) { printf("c%d ", v); }
  ~T() { printf("-%d ", v); }
};
int f(int x) {
  for (int i = 0; i < 3; i++) {
    try {
      T t(i);
      if (i == x)
        goto out;
      if (x == 7)
        goto next;
      if (x == 8)
        throw 1;
    } catch (int) {
      if (i)
        goto out;
    }
    printf("s ");
  next:
    printf("n ");
  }
  return 1;
out:
  return 3;
}
int g(int n) {
  int k = 0;
again: {
  T a(k);
  std::string s = "x";
  s += "y";
  if (++k < n)
    goto again;
  printf("%s ", s.c_str());
}
  return k;
}
int h(int n) {
  int k = 0;
again:
  T a(k);
  std::string s = "x";
  s += "y";
  if (++k < n)
    goto again;
  printf("%s ", s.c_str());
  return k;
}
int two(int n) {
  try {
    try {
      if (n == 1)
        goto a;
      if (n == 2)
        goto b;
    } catch (int) {
    }
    printf("in ");
  a:
    printf("a ");
  } catch (...) {
  }
  return 0;
b:
  return 2;
}
int main() {
  printf("%d %d %d\n", f(1), f(7), f(8));
  printf("%d\n", g(3));
  printf("%d\n", h(3));
  printf("%d %d %d\n", two(0), two(1), two(2));
}
