// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>
#include <cstdlib>
#include <iostream>
#include <new>
struct M {
  std::array<int, 4> a;
  double d;
};
int main() {
  void *m = std::malloc(4096);
  auto *a = new (m) std::array<int, 6>();
  (*a)[5] = 5;
  (*a)[0] = 1;
  std::cout << a->size() << a->back() << a->at(0) << static_cast<int *>(m)[5]
            << '\n';
  auto *b = new (static_cast<char *>(m) + 64) std::array<short, 3>{1, 2, 3};
  int s = 0;
  for (short x : *b)
    s += x;
  std::cout << s << '\n';
  auto *c = static_cast<std::array<int, 2> *>(m);
  c[2][1] = 9;
  std::cout << (*a)[5] << (&c[2] - c) << '\n';
  auto *q = new (static_cast<char *>(m) + 128) M{{1, 2, 3, 4}, 2.5};
  q->a[2] += 4;
  std::cout << q->a[2] << q->d << '\n';
  int (*r)[3] = static_cast<int (*)[3]>(m);
  std::cout << r[1][2] << '\n';
  std::free(m);
}
