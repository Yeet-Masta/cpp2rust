// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <iterator>
#include <memory>
#include <utility>

template <class R> struct V {
  R *r;
  template <class T>
  explicit V(T &&t)
      : r(std::__addressof(static_cast<R &>(std::forward<T>(t)))) {}
  auto begin() const { return std::begin(*r); }
  R &base() const { return *r; }
};

static void test_aa() {
  int a[3] = {1, 2, 3};
  int (*p)[3] = std::addressof(a);
  (*p)[1] = 7;
  printf("%d ", a[1]);
  int (*q)[3] = &a;
  (*q)[2] = 8;
  V<int[3]> v(a);
  printf("%d %d\n", *(v.begin() + 1), v.base()[2]);
}

int main() {
  test_aa();
  return 0;
}
