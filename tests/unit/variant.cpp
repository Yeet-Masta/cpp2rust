#include <cstdio>
#include <string>
#include <variant>
#include <vector>
template <class... Ts> struct ov : Ts... {
  using Ts::operator()...;
};
template <class... Ts> ov(Ts...) -> ov<Ts...>;
struct Circle {
  double r;
};
struct Sq {
  double s;
};
using Shape = std::variant<Circle, Sq>;
struct Area {
  double operator()(const Circle &c) const { return 3 * c.r * c.r; }
  double operator()(const Sq &s) const { return s.s * s.s; }
};
int main() {
  std::variant<int, std::string, double> v;
  printf("%zu %d\n", v.index(), std::get<int>(v));
  v = "hello";
  printf("%zu %s\n", v.index(), std::get<1>(v).c_str());
  v = 2.5;
  printf("%d %g\n", (int)std::holds_alternative<double>(v),
         std::get<double>(v));
  if (auto *p = std::get_if<int>(&v))
    printf("no%d\n", *p);
  else
    printf("null\n");
  auto w = v;
  w = 7;
  printf("%zu %zu %d %d\n", v.index(), w.index(), (int)(v == w), (int)(w < v));
  std::vector<Shape> s;
  s.push_back(Circle{1});
  s.push_back(Sq{3});
  double t = 0;
  for (auto &x : s)
    t += std::visit(Area{}, x);
  printf("%g\n", t);
  std::visit(ov{[](int i) { printf("int %d\n", i); },
                [](const std::string &s) { printf("str %s\n", s.c_str()); },
                [](double d) { printf("dbl %g\n", d); }},
             w);
  std::visit([](auto &x) { x = x + x; }, w);
  printf("%d\n", std::get<0>(w));
  w.emplace<std::string>(3, 'x');
  std::visit(ov{[](int) { printf("i\n"); },
                [](std::string &s) {
                  s += "!";
                  printf("%s\n", s.c_str());
                },
                [](double) {}},
             w);
  int k = std::visit(
      [](const auto &a, const auto &b) -> int {
        return sizeof(a) == sizeof(b) ? 1 : 2;
      },
      s[0], s[1]);
  printf("%d\n", k);
  std::variant<std::monostate, int> m;
  printf("%zu\n", m.index());
  m = 4;
  std::swap(v, w);
  printf("%zu %zu\n", v.index(), w.index());
  auto z = std::move(v);
  printf("%s\n", std::get<std::string>(z).c_str());
  return 0;
}
