// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The object of a call through a pointer to a member comes before the
// arguments.

#include <cstdio>

struct A {
  int a[2];
  A(int x) : a{x, x + 1} { printf("+A "); }
  A(const A &) = delete;
  ~A() { printf("-A "); }
  int *begin() { return a; }
  int *end() { return a + 2; }
};
struct B {
  B() { printf("+B "); }
  B(const B &) = delete;
  ~B() { printf("-B "); }
};
struct D {
  D() { printf("+D "); }
  D(const D &) = delete;
  ~D() { printf("-D "); }
};
struct C {
  A foo(const B &) { return {1}; }
  A bar(const B &) { return {4}; }
  bool b = false;
  bool baz() { return b; }
};
static C c;
static C *qux(const D &) { return &c; }
int main() {
  auto d = qux(D{})->baz() ? &C::bar : &C::foo;
  printf("\n");
  for (const int &r : (qux(D{})->*d)(B{}))
    printf("%d ", r);
  printf("\n");
  for (const int &r : qux(D{})->foo(B{}))
    printf("%d ", r);
  printf("\n");
  (qux(D{})->*d)(B{});
  printf("\n");
  {
    const A &x = (qux(D{})->*d)(B{});
    printf("%d\n", x.a[0]);
  }
  printf("\n");
  A (*fp)(const D &, const B &) = [](const D &, const B &) { return A(7); };
  for (int r : fp(D{}, B{}))
    printf("%d ", r);
  printf("\n");
}
