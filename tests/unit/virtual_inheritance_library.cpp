// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <exception>
#include <map>
#include <stdexcept>
#include <string>
struct A {
  std::string n;
  explicit A(const std::string &n) : n(n) { printf("A(%s) ", n.c_str()); }
  ~A() { printf("~A(%s) ", n.c_str()); }
};
struct B : virtual A {
  B(int t) : A("b") {
    printf("B ");
    if (t == 1)
      throw 1;
  }
  ~B() { printf("~B "); }
};
struct C : virtual A {
  C(int t) : A("c") {
    printf("C ");
    if (t == 2)
      throw 2;
  }
  ~C() { printf("~C "); }
};
struct D : B, C {
  D(int t) : A("d"), B(t), C(t) {
    printf("D ");
    if (t == 3)
      throw 3;
  }
  ~D() { printf("~D "); }
};
struct E1 : virtual std::exception {
  const char *what() const noexcept override { return "e1"; }
};
struct E2 : virtual std::exception {};
struct E3 : E1, E2 {
  int code;
  E3(int c) : code(c) {}
};
template <class T> struct Base {
  T v;
  Base(T v = T()) : v(v) {}
  virtual T get() const { return v; }
  virtual ~Base() = default;
};
template <class T> struct L : virtual Base<T> {
  T l() const { return this->v + this->get(); }
};
template <class T> struct R : virtual Base<T> {
  T get() const override { return this->v * 3; }
};
template <class T> struct LR : L<T>, R<T> {
  LR(T t) : Base<T>(t) {}
};
struct Del : virtual A {
  int k;
  Del(int k, std::string s) : A(s), k(k) {}
  Del() : Del(7, "del") {}
  Del(const char *s) : Del(8, std::string(s) + "!") {}
};
struct Del2 : Del {
  Del2() : A("two"), Del("x") {}
};
struct Priv : private virtual A {
  Priv() : A("p") {}
  const std::string &name() const { return n; }
  using A::n;
};
int main() {
  for (int t = 0; t < 4; t++) {
    try {
      D d(t);
      printf("ok ");
    } catch (int e) {
      printf("caught%d", e);
    }
    printf("\n");
  }
  try {
    throw E3(5);
  } catch (const std::exception &e) {
    printf("%s\n", e.what());
  }
  try {
    throw E3(6);
  } catch (const E2 &e) {
    printf("%s\n", e.what());
  }
  LR<int> x(4);
  const Base<int> &bx = x;
  printf("%d %d\n", x.l(), bx.get());
  LR<double> y(1.5);
  printf("%g\n", y.l());
  Del a;
  Del b("q");
  Del2 c;
  printf("\n%s %d %s %d %s %d\n", a.n.c_str(), a.k, b.n.c_str(), b.k,
         c.n.c_str(), c.k);
  Priv p;
  printf("%s\n", p.name().c_str());
  std::map<int, D> m;
  m.emplace(1, 0);
  printf("%s\n", m.begin()->second.n.c_str());
  D arr[2] = {D(0), D(0)};
  arr[1].n = "z";
  for (auto &d : arr) {
    A &r = d;
    printf("%s ", r.n.c_str());
  }
  printf("\n");
  std::string A::*mp = &A::n;
  printf("%s\n", (a.*mp).c_str());
}
