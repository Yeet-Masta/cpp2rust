// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// dynamic_cast and handlers only find accessible and unambiguous bases.
#include <cstdio>
struct A {
  virtual ~A() {}
};
struct B : private A {
  B *self(A *p) { return dynamic_cast<B *>(p); }
};
struct C : A {};
struct D : protected C {};
struct L : virtual A {};
struct M : virtual A {};
struct E : private L, public M {};
struct X : A {};
struct Y : X {};
struct Z : X {};
struct W : Y, Z {};
int main() {
  B b;
  A *ap = (A *)&b;
  std::printf("%d %d\n", dynamic_cast<B *>(ap) != nullptr,
              b.self(ap) != nullptr);
  D dd;
  ap = (A *)&dd;
  std::printf("%d %d\n", dynamic_cast<D *>(ap) != nullptr,
              dynamic_cast<C *>(ap) != nullptr);
  E e;
  ap = (L *)&e;
  std::printf("%d %d %d\n", dynamic_cast<L *>(ap) != nullptr,
              dynamic_cast<M *>(ap) != nullptr,
              dynamic_cast<E *>(ap) != nullptr);
  W w;
  ap = (Y *)&w;
  std::printf("%d %d %d\n", dynamic_cast<X *>(ap) != nullptr,
              dynamic_cast<Z *>(ap) != nullptr,
              dynamic_cast<W *>(ap) != nullptr);
  try {
    throw &e;
  } catch (L *) {
    std::puts("L");
  } catch (M *) {
    std::puts("M");
  }
  try {
    throw e;
  } catch (L &) {
    std::puts("L");
  } catch (M &) {
    std::puts("M");
  }
  try {
    throw w;
  } catch (X &) {
    std::puts("X");
  } catch (Y &) {
    std::puts("Y");
  }
  try {
    dynamic_cast<B &>((A &)b);
  } catch (...) {
    std::puts("bad");
  }
  return 0;
}
