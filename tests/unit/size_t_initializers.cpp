// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <cstdio>
struct A {
  size_t c = 3UL;
  size_t d;
  size_t e[2] = {1UL, 2UL};
  A() : d(4UL) {}
};
struct G {
  size_t a;
  unsigned long b;
};
int main() {
  A a;
  G g{7UL, (size_t)8};
  size_t *p = new size_t(5UL);
  size_t z{6UL};
  auto l = [q = size_t(9UL)] { return q; };
  printf("%zu %zu %zu %zu %zu %lu %zu %zu\n", a.c, a.d, a.e[1], *p, g.a, g.b, z,
         l());
  delete p;
}
