// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arrays that are allocated and discarded, and copies.
#include <iostream>
struct A {
  A() { std::cout << "A\n"; }
  A(const A &) { std::cout << "copy\n"; }
  ~A() { std::cout << "~A\n"; }
  int v = 3;
};
struct C : A {};
int main() {
  A a;
  a;
  A &r = a;
  r;
  A *p = &a;
  *p;
  p->v;
  A b[2];
  b[1];
  b;
  ({
    A c;
    c;
    ;
  });
  std::cout << reinterpret_cast<std::size_t>(&static_cast<C *>(nullptr)->v)
            << '\n';
  std::cout << (std::size_t)&((C *)0)->v << '\n';
}
