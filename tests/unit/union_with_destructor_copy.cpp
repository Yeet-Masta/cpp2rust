// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Unions with members that have destructors.

#include <cstdio>
#include <new>
struct T {
  int v;
  T(int v) : v(v) {}
  T(const T &) = default;
  ~T() { std::printf("~T %d\n", v); }
};
union U {
  int i;
  T t;
  U() : i(0) {}
  ~U() {}
};
struct N {
  union {
    int a;
    struct {
      short lo, hi;
    };
    float f;
  };
  int k;
};
union W {
  struct {
    int tag;
    int x;
  } a;
  struct {
    int tag;
    double d;
  } b;
  int tag;
};
int main() {
  U u;
  new (&u.t) T(5);
  std::printf("%d\n", u.t.v);
  u.t.~T();
  u.i = 7;
  std::printf("%d\n", u.i);
  N n;
  n.a = 0x00020001;
  n.k = 1;
  std::printf("%d %d\n", n.lo, n.hi);
  N m = n;
  m.hi = 9;
  std::printf("%x %x\n", m.a, n.a);
  W w;
  w.b = {2, 1.5};
  std::printf("%d %g\n", w.tag, w.b.d);
  w.a = {1, 4};
  std::printf("%d %d\n", w.b.tag, w.a.x);
  return 0;
}
