// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
struct A {
  int k;
  union {
    int i;
    double d;
    const char *s;
  };
  A(int v) : k(0), i(v) {}
  A(double v) : k(1), d(v) {}
  A(const char *v) : k(2), s(v) {}
};
struct B {
  union {
    struct {
      int x, y;
    };
    long both;
  };
  struct {
    int p;
    int q = 9;
  };
  B() : x(1), y(2), p(3) {}
  explicit B(long b) : both(b), p(1), q(4) {}
};
struct C {
  union {
    int a = 5;
    float f;
  };
  int z;
};
struct D {
  union {
    int a = 6;
    float f;
  };
  D() {}
  D(float f) : f(f) {}
};
struct S {
  enum { I, T } k;
  union {
    int i;
    std::string t;
  };
  S(int v) : k(I), i(v) {}
  S(std::string v) : k(T), t(std::move(v)) {}
  S(const S &o) : k(o.k) {
    if (k == T)
      new (&t) std::string(o.t);
    else
      i = o.i;
  }
  ~S() {
    if (k == T)
      t.~basic_string();
  }
};
int main() {
  A a(3), b(2.5), c("str");
  std::cout << a.i << b.d << c.s << '\n';
  B d;
  std::cout << d.x << d.y << d.p << d.q << '\n';
  B e(7L);
  std::cout << e.both << e.p << e.q << '\n';
  C f{};
  D g, h(1.5f);
  std::cout << f.a << g.a << h.f << '\n';
  S s(4), t(std::string("text")), u = t;
  std::cout << s.i << t.t << u.t << '\n';
}
