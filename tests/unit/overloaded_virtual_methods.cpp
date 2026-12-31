// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
struct A;
struct B;
struct V {
  virtual void visit(const A &) = 0;
  virtual void visit(const B &) = 0;
};
struct A {
  int x = 1;
  void accept(V &v) const { v.visit(*this); }
};
struct B {
  int y = 2;
  void accept(V &v) const { v.visit(*this); }
};
struct P : V {
  int n = 0;
  void visit(const A &a) override { n += a.x; }
  void visit(const B &b) override { n += 10 * b.y; }
};
struct Q : V {
  void visit(const B &b) override { std::cout << "B" << b.y; }
  void visit(int) { std::cout << "int"; }
  void visit(const A &a) override { std::cout << "A" << a.x; }
};
int main() {
  P p;
  Q q;
  A a;
  B b;
  a.accept(p);
  b.accept(p);
  a.accept(q);
  b.accept(q);
  q.visit(3);
  std::cout << p.n << '\n';
}
