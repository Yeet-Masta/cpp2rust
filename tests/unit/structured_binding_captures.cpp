// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Lambdas that capture structured bindings, and pointers to abstract members.

#include <cstdio>
#include <map>
#include <string>
#include <tuple>
struct Shape {
  virtual double area() const = 0;
  virtual void scale(double) = 0;
  virtual ~Shape() = default;
};
double Shape::area() const { return -1; }
struct Sq : Shape {
  double s;
  Sq(double s) : s(s) {}
  double area() const override { return s * s + Shape::area() + 1; }
  void scale(double k) override { s *= k; }
};
struct Ci : Shape {
  double r = 1;
  double area() const override { return 3 * r * r; }
  void scale(double k) override { r += k; }
};
struct Reg {
  std::string name;
  double (Shape::*get)() const;
  void (Shape::*set)(double);
};
struct T3 {
  std::string a, b;
  int c;
};
std::tuple<int, std::string> mk() { return {4, "tp"}; }
template <class... Ts> struct Ov : Ts... {
  using Ts::operator()...;
};
template <class... Ts> Ov(Ts...) -> Ov<Ts...>;
int main() {
  Reg r{"area", &Shape::area, &Shape::scale};
  Sq q(2);
  Ci c;
  Shape *arr[] = {&q, &c};
  for (Shape *p : arr) {
    (p->*r.set)(2);
    std::printf("%g ", (p->*r.get)());
  }
  std::printf("%s\n", r.name.c_str());
  T3 t{"x", "y", 5};
  auto &[a, b, k] = t;
  auto f = [=] { return a + b + std::to_string(k); };
  a = "changed";
  std::printf("%s %s\n", f().c_str(), t.a.c_str());
  auto [n, s] = mk();
  auto g = [&n, s = s]() mutable {
    n++;
    s += "!";
    return s;
  };
  g();
  std::printf("%d %s %s\n", n, g().c_str(), s.c_str());
  auto h = [&] {
    k = 9;
    b += "z";
  };
  h();
  std::printf("%d %s\n", t.c, t.b.c_str());
  std::map<std::string, int> m{{"one", 1}, {"two", 2}};
  int sum = 0;
  for (auto &[key, v] : m) {
    auto add = [&, w = v * 10] {
      sum += v + w;
      v = 0;
    };
    add();
  }
  std::printf("%d %d\n", sum, m["one"]);
  constexpr struct {
    int z = 3;
  } kk;
  constexpr auto pm = &decltype(kk)::z;
  auto l = [=] { return kk.*pm; };
  std::printf("%d\n", l());
  Ov o{[](int i) { return i + 1; }, [](const char *p) { return (int)p[0]; }};
  std::printf("%d %d\n", o(1), o("A"));
  int *ip = &k;
  void *v1 = ip, *v2 = &t;
  std::printf("%d\n", v1 > v2);
  return 0;
}
