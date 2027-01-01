// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Exceptions destroy the parts of an object that were constructed before.
#include <cstdio>
int d;
struct A {
  int i;
  A() {}
  ~A() { ++d; }
};
A f() { return A(); }
struct B {
  A a;
  B() : a(static_cast<A &&>(f())) {}
};
struct E {
  ~E() { std::puts("~E"); }
};
struct C1 {
  E b;
  int n;
};
struct C2 {
  int i;
  E b;
  int n;
};
int thrower() {
  throw 24;
  return 42;
}
struct D : E {
  D() { throw 1; }
};
struct F {
  E e;
  F() { throw 2; }
};
struct G : E {
  E e;
  int n;
  G() : n(thrower()) {}
};
int main() {
  {
    B b;
  }
  std::printf("%d\n", d);
  try {
    C1 c{{}, thrower()};
  } catch (...) {
    std::puts("c1");
  }
  try {
    C2 c{1, {}, thrower()};
  } catch (...) {
    std::puts("c2");
  }
  try {
    D x;
  } catch (...) {
    std::puts("d");
  }
  try {
    F x;
  } catch (...) {
    std::puts("f");
  }
  try {
    G x;
  } catch (...) {
    std::puts("g");
  }
  try {
    D *x = new D;
    delete x;
  } catch (...) {
    std::puts("new");
  }
  try {
    E es[2] = {E(), (thrower(), E())};
  } catch (...) {
    std::puts("array");
  }
  return 0;
}
