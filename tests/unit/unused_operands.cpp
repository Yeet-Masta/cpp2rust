// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Operands whose value isn't used are evaluated, and assigned objects only
// once.
#include <cstdio>
// Objects whose members are static are evaluated too.
struct S {
  static int i;
  static int f() { return 3; }
  S *foo() {
    i = 0;
    return this;
  }
};
int S::i = 1;
int c;
S g() {
  ++c;
  return S();
}
S &r() {
  static S s;
  c += 10;
  return s;
}
S many[3];
int *nothing(int *p = (c += 100, nullptr)) { return p; }
typedef decltype(nullptr) nul;
nul n;
const nul &fn() {
  c += 1000;
  return n;
}
int a[4] = {1, 2, 3, 4};
struct A {
  virtual A &operator=(const A &) {
    std::puts("assign");
    return *this;
  }
  virtual ~A() = default;
};
A &left() {
  std::puts("left");
  static A x;
  return x;
}
A &right() {
  std::puts("right");
  static A x;
  return x;
}
struct P {
  int x;
};
struct Q : P {};
int main() {
  std::printf("%d\n", g().f());
  g().i = 42;
  std::printf("%d %d\n", c, S::i);
  S *s = new S;
  std::printf("%d\n", (s->foo())->i);
  std::printf("%d %d\n", r().f(), r().f());
  int i = 0;
  many[i++].f();
  std::printf("%d %d\n", c, i);
  std::printf("%d\n", nothing() == nullptr);
  int *np = fn();
  std::printf("%d %d\n", c, np == nullptr);
  int b = 1, *x = a;
  int t = (b = 4, x)[(b *= 2, 3)];
  std::printf("%d %d\n", b, t);
  t = x[(b = 3, 2)];
  std::printf("%d %d\n", b, t);
  left() = right();
  P p = P{} = P{7};
  Q q = Q{} = Q{{8}};
  std::printf("%d %d\n", p.x, q.x);
  delete s;
  return 0;
}
