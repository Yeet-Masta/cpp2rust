// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <cstdio>
#include <iterator>

template <class I, class S>
std::iter_difference_t<I> f(I &it, std::iter_difference_t<I> n, S b) {
  const auto d = b - it;
  if (d > 0 ? n >= d : n <= d)
    return n - d;
  return n;
}
template <class I> long g(I a, I b, long n, std::ptrdiff_t m) {
  auto d = b - a;
  const auto e = b - a;
  ptrdiff_t k = b - a;
  return (n >= d) + (m >= d) * 2 + (m >= e) * 4 + (k <= n) * 8 + (d == k) * 16 +
         (d == e) * 32;
}

static void test_df() {
  int a[5];
  int *p = a;
  printf("%d %d\n", (int)f(p, 6, a + 5), (int)g(a, a + 3, 2, 5));
}

static void test_df2() {
  int a[5];
  int *p = a, *q = a + 3;
  auto d = q - p;
  ptrdiff_t m = 5;
  long l = 5;
  bool b1 = m >= d;
  bool b2 = d >= m;
  bool b3 = d >= l;
  bool b4 = m >= l;
  auto z = sizeof(int);
  size_t s = 3;
  unsigned long u = 4;
  bool b5 = s < z, b6 = z < u, b7 = z < s;
  printf("%d%d%d%d%d%d%d\n", b1, b2, b3, b4, b5, b6, b7);
}

int main() {
  test_df();
  test_df2();
  return 0;
}
