// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The order in which C++17 evaluates operands, and labels of blocks.

#include <cstdio>
#include <cstdlib>
int f(int i) {
  printf("f%d ", i);
  return i;
}
struct A {
  int v;
  A(int i) : v(f(i)) {}
  A &m(int i, int j) {
    f(j);
    return *this;
  }
  int operator<<(int) { return 0; }
  A &operator=(const A &) { return *this; }
  A &operator+=(int) { return *this; }
};
struct B {
  int v;
  B() : v(0) {}
  B(int i) : v(f(i)) {}
};
int operator>>(A &, int) { return 0; }
A a(0);
B b;
static int si;
A *afn(int i) {
  f(i);
  return &a;
}
A &aref(int i) {
  f(i);
  return a;
}
B bval(int i) { return B(i); }
B &bref(int i) {
  f(i);
  return b;
}
int *ip(int i) {
  f(i);
  return &si;
}
int &iref(int i) {
  f(i);
  return si;
}
auto pm(int i) {
  f(i);
  return &A::m;
}
struct P {
  int x = 0;
  P &operator++() {
    ++x;
    return *this;
  }
};
struct Q {
  P p, q;
  Q(P a, P b) : p{a}, q{b} {}
};
struct R {
  int p, q;
  R(int a, int b) : p{a}, q{b} {}
};
struct D {
  int d;
  void foo(int x, D *y) {
    printf("%d\n", (int)(y - this));
    d = x;
  }
};
D d[2] = {{1}, {2}};
int main() {
  A(1).m(f(2), 3).m(f(4), 5);
  puts("");
  aref(6).m(f(7), 8);
  puts("");
  (aref(9).*pm(10))(f(11), 12);
  puts("");
  afn(12)->m(f(13), 14);
  puts("");
  (afn(15)->*pm(16))(f(17), 18);
  puts("");
  aref(19) = A(18);
  puts("");
  iref(21) = f(20);
  puts("");
  aref(23) += f(22);
  puts("");
  bref(25) = bval(24);
  puts("");
  (f(27), b) = bval(26);
  puts("");
  int ar[4] = {};
  int i = 0;
  ar[i++] = i;
  printf("%d\n", ar[0]);
  afn(20)[f(21) - 21].m(f(22), 23);
  puts("");
  ip(24)[f(25) - 25] = 0;
  puts("");
  (f(20) - 20)[afn(21)].m(f(22), 23);
  puts("");
  (f(24) - 24)[ip(25)] = 0;
  puts("");
  printf("%d\n", (f(1) - 1)[ip(2)]);
  aref(24) << f(25);
  iref(26) << f(27);
  aref(26) >> f(27);
  iref(28) >> f(29);
  puts("");
  i = 0;
  R r{++i, ++i};
  printf("%d %d\n", r.p, r.q);
  int &j = i;
  R s{++j, ++j};
  printf("%d %d\n", s.p, s.q);
  i = 0;
  R t{(int &)++i, (int &)++i};
  printf("%d %d\n", t.p, t.q);
  P p;
  Q q{++p, ++p};
  printf("%d %d\n", q.p.x, q.q.x);
  D *dp = &d[0];
  dp->foo(3, ++dp);
  printf("%d %d\n", d[0].d, d[1].d);
  int x[4] = {1, 2, 3, 4};
  int bb = 1;
  int *xp = x;
  int z = (bb = 4, xp)[(bb *= 2, 3)];
  printf("%d %d\n", bb, z);
  bb = 1;
  z = (bb = 3, 2)[(bb *= 2, xp)];
  printf("%d %d\n", bb, z);
  int l = 0, k = 0;
outer:
  if (k)
    return 0;
  ({
    __label__ outer;
  outer:
    if (++l < 3)
      goto outer;
  });
  printf("%d\n", l);
  k = 1;
  goto outer;
}
