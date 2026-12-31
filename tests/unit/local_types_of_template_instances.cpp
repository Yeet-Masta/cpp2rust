// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <functional>
#include <iostream>
#include <map>
#include <memory>
#include <string>
#include <vector>
template <class T> struct Holder {
  T v;
  std::string who() const { return v.name(); }
  struct In {
    int k;
  } in;
};
template <class T> std::string f() {
  struct L {
    T x;
    std::string name() const { return "f" + std::to_string(sizeof(T)); }
  };
  Holder<L> h{};
  h.in.k = 3;
  std::vector<L> v(2);
  return h.who() + std::to_string(h.in.k + v.size());
}
std::string g() {
  struct L {
    std::string name() const { return "g"; }
  };
  return Holder<L>{}.who();
}
namespace {
struct L {
  std::string name() const { return "anon"; }
};
} // namespace
struct Ev {
  std::map<std::string, std::vector<std::function<void(const std::string &)>>>
      h;
  template <class F> void on(const std::string &n, F f) {
    h[n].push_back([f](const std::string &a) { f(a); });
  }
  template <class T>
  void bind(const std::string &n, T *o, void (T::*m)(const std::string &)) {
    on(n, [o, m](const std::string &a) { (o->*m)(a); });
  }
  void fire(const std::string &n, const std::string &a) {
    for (auto &f : h[n])
      f(a);
  }
};
struct A {
  int n = 0;
  void hit(const std::string &s) { n += s.size(); }
};
struct B {
  std::string s;
  void hit(const std::string &x) { s += x; }
};
template <int N> struct Apply {
  template <class F> static int run(F f) { return f(N); }
};
template <class T, T V, T W> struct Pair2 {
  static T get() { return V + W; }
};
struct Reg {
  template <int (*F)(int)> int call(int x) { return F(x); }
  template <const char *P> std::string s() { return P; }
};
int dbl(int x) { return 2 * x; }
int neg(int x) { return -x; }
constexpr char P1[] = "p1";
constexpr char P2[] = "p2";
template <class T> auto counter() {
  return std::make_shared<std::function<T()>>(
      [c = T()]() mutable { return c += 1; });
}
int main() {
  std::cout << f<int>() << f<double>() << g() << Holder<L>{}.who() << '\n';
  Ev e;
  A a;
  B b;
  e.bind("x", &a, &A::hit);
  e.bind("x", &b, &B::hit);
  int z = 0;
  e.on("x", [&](const std::string &) { ++z; });
  e.on("x", [&](const std::string &s) { z += s[0] == 'h'; });
  e.fire("x", "hey");
  e.fire("x", "yo");
  std::cout << a.n << b.s << z << '\n';
  std::cout << Apply<2>::run([](int x) { return x * 2; })
            << Apply<3>::run([](auto x) { return x + 1; })
            << Pair2<long, 1, 2>::get() << Pair2<char, 'a', 1>::get() << '\n';
  Reg r;
  std::cout << r.call<dbl>(4) << r.call<neg>(4) << r.s<P1>() << r.s<P2>()
            << '\n';
  auto c = counter<int>();
  auto d = counter<double>();
  (*c)();
  std::cout << (*c)() << (*d)() << '\n';
}
