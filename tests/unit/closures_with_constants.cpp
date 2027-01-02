// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A closure with a constant capture copies it when it is moved.
#include <cstdio>
#include <utility>
// a closure with a constant capture is copied when it is moved
struct T {
  int n;
  T(int n) : n(n) {}
  T(const T &o) : n(o.n) { printf("copy "); }
  T(T &&o) : n(o.n) {
    o.n = 0;
    printf("move ");
  }
};
int main() {
  const T c(4);
  T m(5);
  auto f = [c, m] { printf("%d %d\n", c.n, m.n); };
  printf("\n");
  f();
  auto g = std::move(f);
  printf("\n");
  f();
  g();
}
