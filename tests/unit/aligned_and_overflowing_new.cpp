// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// New expressions with alignments, impossible lengths and arrays of arrays.

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <new>
struct A {
  int i;
  A() : i(3) {}
  ~A() { printf("~%d ", i); }
};
struct alignas(128) Big {
  char c[128];
};
typedef int Row[3];
struct N {
  char b[256];
  static void *operator new[](std::size_t n) {
    if (n != std::size_t(-1)) {
      printf("new %zu\n", n);
      return std::malloc(n);
    }
    throw std::bad_alloc();
  }
  static void operator delete[](void *p) { std::free(p); }
};
int main() {
  A *a = new (std::align_val_t(64)) A;
  printf("%d %d\n", (int)((std::uintptr_t)a % 64), a->i);
  a->~A();
  ::operator delete(a, std::align_val_t(64));
  float *f = new (std::align_val_t(256)) float[10];
  f[9] = 2;
  printf("%d %g\n", (int)((std::uintptr_t)f % 256), f[9]);
  ::operator delete[](f, std::align_val_t(256));
  Big *b = new Big[2];
  printf("%d\n", (int)((std::uintptr_t)b % 128));
  delete[] b;
  int *q = new (std::align_val_t(32), std::nothrow) int(5);
  printf("%d %d\n", (int)((std::uintptr_t)q % 32), *q);
  ::operator delete(q, std::align_val_t(32));
  void *m = ::operator new(100, std::align_val_t(512));
  printf("%d\n", (int)((std::uintptr_t)m % 512));
  ::operator delete(m, std::align_val_t(512));
  volatile std::size_t big = -1;
  try {
    N *n = new N[big];
    printf("no\n");
    delete[] n;
  } catch (std::bad_alloc &) {
    printf("bad\n");
  }
  N *n = new N[2];
  delete[] n;
  Row *r = new Row[2];
  r[1][2] = 4;
  printf("%d\n", r[1][2]);
  delete[] r;
  typedef A Pair[2];
  Pair *pairs = new Pair[3];
  pairs[2][1].i = 7;
  for (int i = 0; i < 3; ++i)
    printf("%d ", pairs[i][1].i);
  delete[] pairs;
  printf("\n");
}
