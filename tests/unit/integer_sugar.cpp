// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Integers of the types of sizes and differences.
#include <cstddef>
#include <cstdio>
#include <vector>
long f(ptrdiff_t x) { return x; }
ptrdiff_t g(long x) { return x; }
template <class A, class B> auto h(const A &a, const B &b) -> decltype(a - b) {
  return a - b;
}
long k(int *a, int *b) { return b - a; }
long m(std::vector<int> &v) { return v.end() - v.begin(); }
ptrdiff_t n(std::vector<int> &v) {
  std::vector<int>::const_iterator b = v.begin();
  return v.end() - b;
}
int main() {
  int x[4];
  std::vector<int> v(3);
  std::vector<int>::const_iterator b = v.begin();
  printf("%ld %td %td %ld %ld %td %td\n", f(3), g(4), h(x + 3, x), k(x, x + 4),
         m(v), n(v), h(v.end(), b));
}
