// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
struct I {
  int v;
  I(int v) : v(v) {}
  I(const I &o) : v(o.v) {}
};
struct C {
  int v;
  C(int v) : v(v) {}
  C(const C &o) : v(o.v) {}
  ~C() {}
};
struct B {
  int base;
  int f(I i, int k) { return base + i.v + k; }
  int g(C i, const int &k) { return base + i.v + k; }
  int h(const I &i) { return base + i.v; }
};
struct D : B {};
B *rb(B *b) {
  printf("r ");
  return b;
}
D *rd(D *b) {
  printf("r ");
  return b;
}
B &rr(B &b) {
  printf("r ");
  return b;
}
int a(int x) {
  printf("a%d ", x);
  return x;
}
int main() {
  B b{1};
  D d;
  d.base = 2;
  printf("%d\n", rb(&b)->f(a(3), a(4)));
  printf("%d\n", rb(&b)->g(a(3), a(4)));
  printf("%d\n", rb(&b)->h(a(3)));
  printf("%d\n", rd(&d)->f(a(3), a(4)));
  printf("%d\n", rd(&d)->g(a(3), a(4)));
  printf("%d\n", rd(&d)->h(a(3)));
  printf("%d\n", rr(b).g(a(3), a(4)));
}
struct V {
  int b;
  virtual int f(I i, const int &k) { return b + i.v + k; }
};
struct W : V {
  int f(I i, const int &k) override { return i.v * k; }
};
V *rv(V *v) {
  printf("r ");
  return v;
}
struct O {
  int n = 0;
  O &operator<<(I i) {
    n += i.v;
    return *this;
  }
  int operator[](I i) { return n + i.v; }
  int operator()(I i, const int &j) { return n + i.v + j; }
  O &operator+=(I i) {
    n += i.v;
    return *this;
  }
};
struct F {
  int n = 0;
};
F &operator<<(F &f, const int &x) {
  f.n += x;
  return f;
}
F &operator>>(F &f, I x) {
  f.n += x.v;
  return f;
}
O &ro(O &o) {
  printf("r ");
  return o;
}
F &rf(F &o) {
  printf("r ");
  return o;
}
struct Run {
  Run() {
    W w;
    w.b = 5;
    printf("%d\n", rv(&w)->f(a(3), a(4)));
    O o;
    ro(o) << a(1) << a(2);
    printf("%d\n", ro(o)[a(3)]);
    printf("%d\n", ro(o)(a(4), a(5)));
    ro(o) += a(6);
    printf("%d\n", o.n);
    F f;
    rf(f) << a(1) << a(2);
    rf(f) >> a(3) >> a(4);
    printf("%d\n", f.n);
  }
} run;
