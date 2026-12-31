// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <memory>
#include <string>
struct B {
  virtual ~B() { std::cout << "~B "; }
  virtual std::string n() const { return "B"; }
  int b = 1;
};
struct D : B {
  std::string s;
  D(std::string s) : s(s) { b = 2; }
  ~D() override { std::cout << "~D "; }
  std::string n() const override { return "D" + s; }
};
std::string f(const B &b) { return b.n(); }
std::string g(B &&b) { return b.n() + "&&"; }
D mk() { return D("mk"); }
struct P {
  int p = 5;
};
struct M {
  int m = 6;
};
struct Q : P, M {
  int q = 7;
  Q() = default;
  Q(int x) : q(x) {}
};
int h(const M &m) { return m.m + static_cast<const Q &>(m).q; }
struct R {
  const B &r;
};
std::string dflt(const B &b = D("def")) { return b.n(); }
const B &pass(const B &b) { return b; }
int main() {
  std::cout << f(D("x")) << ' ';
  std::cout << f(mk()) << ' ' << g(mk()) << ' ' << dflt() << '\n';
  const B &b = D("life");
  std::cout << b.n() << b.b << '\n';
  B &&c = mk();
  std::cout << c.n() << '\n';
  std::cout << h(Q()) << h(Q(9)) << h(Q{}) << '\n';
  {
    R r{D("agg")};
    std::cout << r.r.n() << "\n";
  }
  std::cout << pass(D("p")).n() << '\n';
  try {
    throw D("t");
  } catch (const B &e) {
    std::cout << e.n() << '\n';
  }
  const M &m = Q(3);
  std::cout << h(m) << '\n';
  static const B &st = D("st");
  std::cout << st.n() << '\n';
  auto l = [](const B &b) { return b.n(); };
  std::cout << l(D("lam")) << '\n';
}
