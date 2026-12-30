// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <string>
struct A {
  int a;
  std::string s;
  A(int a = 1) : a(a), s("s") { printf("A%d ", a); }
  A(const A &o) : a(o.a), s(o.s) { printf("cA "); }
  A &operator=(const A &o) {
    a = o.a;
    printf("=A ");
    return *this;
  }
  virtual ~A() { printf("~A%d ", a); }
  virtual int f() const { return a; }
  virtual int g() { return 10 * a; }
};
struct B : virtual A {
  int b = 2;
  B() : A(20) { printf("B%d%d ", a, f()); }
  ~B() { printf("~B%d ", f()); }
  int f() const override { return 100 + b; }
};
struct C : virtual A {
  int c = 3;
  C() : A(30) { printf("C%d ", f()); }
  ~C() { printf("~C "); }
  int g() override { return 200 + c + a; }
  virtual int h() { return c; }
};
struct D : B, C {
  int d = 4;
  D() : A(5) { printf("D%d ", f()); }
  D(int x) : A(x), d(x) {}
  ~D() { printf("~D "); }
  int h() override { return d + b; }
};
struct E : D {
  int e = 5;
  int f() const override { return 1000; }
};
int use(A &a) { return a.f() + a.g(); }
int main() {
  {
    B b;
    printf("\n%d %d\n", b.a, use(b));
  }
  {
    D d;
    d.a = 7;
    B &b = d;
    C &c = d;
    A &a = d;
    printf("\n%d %d %d %d %d\n", b.a, c.a, a.a, use(d), c.h());
    b.a = 9;
    printf("%d %d\n", c.a, (&c.a == &a.a));
  }
  printf("\n");
  {
    D d(6);
    D e = d;
    printf("%d %d ", e.a, e.d);
    e.a = 1;
    e = d;
    printf("%d\n", e.a);
  }
  printf("\n");
  {
    A *p = new E;
    printf("\n%d\n", use(*p));
    C *c = dynamic_cast<C *>(p);
    B *b = dynamic_cast<B *>(c);
    E *e = dynamic_cast<E *>(b);
    printf("%d %d %d\n", c->c, b->b, e->e);
    delete p;
  }
  printf("\n");
}
