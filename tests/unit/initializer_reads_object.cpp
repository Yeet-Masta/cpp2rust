// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <string>

struct P {
  int a;
  int b;
};
struct Q {
  std::string s;
  size_t n;
  P p;
  int arr[3];
};
struct N {
  N *self;
  int v;
};
template <class T> struct R {
  T min;
  T max;
};

static void test_si1() {
  P p = {3, p.a + 1};
  printf("%d %d\n", p.a, p.b);
  Q q = {"hello", q.s.size(), {1, q.p.a + 1}, {4, q.arr[0] + 1, q.arr[1] * 2}};
  printf("%s %zu %d %d %d %d\n", q.s.c_str(), q.n, q.p.a, q.p.b, q.arr[1],
         q.arr[2]);
  int a[4] = {1, a[0] + 1, a[1] + a[0]};
  printf("%d %d %d %d\n", a[0], a[1], a[2], a[3]);
  N n = {&n, 5};
  printf("%d\n", n.self->v);
  R<std::string> r = {"x", r.min};
  r.max += "y";
  printf("%s %s\n", r.min.c_str(), r.max.c_str());
  int z = 3;
  R<int> k = {z, k.min};
  printf("%d\n", k.max);
}

int main() {
  test_si1();
  return 0;
}
