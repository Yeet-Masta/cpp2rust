// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <cstdio>
template <size_t N, long L> struct A {
  size_t c = N;
  long l = L;
  size_t d;
  A() : d(N) {
    size_t *p = new size_t(N);
    d += *p;
    delete p;
  }
  size_t f() const { return N; }
};
template <size_t N> size_t g(const size_t &x = N) { return x + N; }
int main() {
  A<3, 4> a;
  printf("%zu %ld %zu %zu %zu\n", a.c, a.l, a.d, a.f(), g<5>());
}
