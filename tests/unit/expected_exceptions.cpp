// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <expected>
#include <iostream>
#include <stdexcept>
#include <string>
static int budget = 100;
template <int Id, bool Nothrow> struct Obj {
  int v;
  Obj(int x) : v(x) { std::cout << Id << "+" << v << " "; }
  Obj(const Obj &o) : v(o.v) {
    if (--budget < 0)
      throw std::runtime_error("copy");
    std::cout << Id << "c" << v << " ";
  }
  Obj(Obj &&o) noexcept(Nothrow) : v(o.v) {
    if (!Nothrow && --budget < 0)
      throw std::runtime_error("move");
    o.v = 0;
    std::cout << Id << "m" << v << " ";
  }
  Obj &operator=(const Obj &o) {
    v = o.v;
    std::cout << Id << "=" << v << " ";
    return *this;
  }
  Obj &operator=(Obj &&o) noexcept(Nothrow) {
    v = o.v;
    o.v = 0;
    std::cout << Id << "<" << v << " ";
    return *this;
  }
  ~Obj() { std::cout << Id << "-" << v << " "; }
};
template <class X> static void show(const X &x) {
  if (x)
    std::cout << "[v" << x->v << "] ";
  else
    std::cout << "[e" << x.error().v << "] ";
}
template <bool A, bool B> static void run() {
  using T = Obj<1, A>;
  using E = Obj<2, B>;
  using X = std::expected<T, E>;
  std::cout << "== " << A << B << "\n";
  X a(std::in_place, 5), b(std::unexpect, 6);
  std::cout << "\ncopy ";
  {
    X c(a);
    X d(b);
    show(c);
    show(d);
  }
  std::cout << "\nassign ";
  {
    X c(a);
    c = b;
    show(c);
    c = a;
    show(c);
    c = a;
  }
  std::cout << "\nmove ";
  {
    X c(a), d(b);
    c = std::move(d);
    show(c);
    show(d);
    c = X(std::in_place, 8);
    show(c);
  }
  std::cout << "\nswap ";
  {
    X c(a), d(b);
    c.swap(d);
    show(c);
    show(d);
    c.swap(d);
    show(c);
    show(d);
  }
  std::cout << "\nthrow ";
  {
    X c(a);
    budget = 0;
    try {
      c = b;
      std::cout << "ok ";
    } catch (const std::exception &e) {
      std::cout << e.what() << " ";
    }
    budget = 100;
    show(c);
  }
  std::cout << "\nfunc ";
  {
    auto r = X(a).transform([](T &&t) { return T(t.v + 1); });
    show(r);
    auto s = b.transform_error([](const E &e) { return E(e.v * 2); });
    show(s);
  }
  std::cout << "\nend ";
}
int main() {
  run<true, true>();
  run<false, true>();
  run<true, false>();
  std::cout << "\n";
}
