// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to void that are cast to bases of the object.

#include <cstdio>
#include <typeinfo>
struct A {
  virtual void f() {}
  int x;
  A(int n) : x(n) {}
};
struct B : A {
  int y;
  B(int n) : A(n - 1), y(n) {}
};
struct Z {
  virtual ~Z() {}
  int z = 9;
};
struct C : B, Z {
  C() : B(7) {}
};
int main() {
  B b(2);
  A *bp = &b;
  void *vp = dynamic_cast<void *>(bp);
  printf("%d %d\n", ((A *)vp)->x, ((B *)vp)->y);
  C c;
  Z *z = &c;
  void *most = dynamic_cast<void *>(z);
  printf("%d %d %d\n", most == &c, ((A *)most)->x, ((C *)most)->z);
  void *v = &c;
  A *a = static_cast<A *>(v);
  printf("%d %d\n", a->x, typeid(*a) == typeid(C));
}
