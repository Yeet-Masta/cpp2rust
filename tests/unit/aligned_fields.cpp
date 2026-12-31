// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <cstdint>
#include <cstdio>
struct Line {
  char c;
  alignas(16) int v;
  char d;
  alignas(8) char e;
};
struct alignas(32) Big {
  int a;
};
struct Holder {
  char c;
  Big b;
  int &r;
  Holder(int &x) : c('h'), b{4}, r(x) {}
};
struct Base {
  char c = 'b';
};
struct Der : Base {
  alignas(double) int k = 5;
};
struct Mix {
  short s;
  int : 0;
  unsigned f : 3;
  alignas(8) short t;
};
int main() {
  Line l{'a', 1, 'b', 'c'};
  std::printf("%zu %zu %zu %zu %zu %zu\n", sizeof(Line), alignof(Line),
              offsetof(Line, v), offsetof(Line, d), offsetof(Line, e),
              sizeof(Big));
  std::printf("%d %d\n", (int)((uintptr_t)&l.v % 16),
              (int)((uintptr_t)&l.e - (uintptr_t)&l.d));
  int x = 3;
  Holder h(x);
  std::printf("%zu %d %d %d\n", sizeof(Holder), h.b.a, h.r,
              (int)((uintptr_t)&h.b % 32));
  Der d;
  std::printf("%zu %d %c\n", sizeof(Der), d.k, d.c);
  Mix m{1, 2, 3};
  m.f = 5;
  std::printf("%zu %d %d %d\n", sizeof(Mix), m.s, m.f, m.t);
  auto *n = new Line{'x', 2, 'y', 'z'};
  std::printf("%c%d%c%c\n", n->c, n->v, n->d, n->e);
  delete n;
}
