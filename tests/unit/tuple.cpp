#include <cstdio>
#include <functional>
#include <map>
#include <memory>
#include <string>
#include <tuple>
struct Pt {
  int x, y;
  Pt(int x, int y) : x(x), y(y) {}
};
std::tuple<int, std::string, double> mk() { return {1, "one", 1.5}; }
int main() {
  auto t = std::make_tuple(1, 2.5, std::string("x"));
  printf("%d %g %s\n", std::get<0>(t), std::get<1>(t), std::get<2>(t).c_str());
  std::get<0>(t) = 7;
  auto [a, b, c] = t;
  printf("%d %g %s\n", a, b, c.c_str());
  int i;
  std::string s;
  std::tie(i, s, std::ignore) = mk();
  printf("%d %s\n", i, s.c_str());
  int p = 1, q = 2;
  std::tie(p, q) = std::make_tuple(q, p);
  printf("%d %d\n", p, q);
  std::tuple<int, int> u(1, 2), v(1, 3);
  printf("%d%d%d %zu\n", (int)(u < v), (int)(u == v), (int)(u != v),
         std::tuple_size<decltype(u)>::value);
  auto w = std::tuple_cat(u, std::make_tuple(9L), v);
  printf("%ld %d\n", std::get<2>(w), std::get<4>(w));
  printf("%d\n", std::apply([](int x, int y) { return x * 10 + y; }, v));
  auto pt = std::make_from_tuple<Pt>(v);
  printf("%d\n", pt.y);
  std::tuple<std::unique_ptr<int>, int> up(std::make_unique<int>(3), 4);
  auto uq = std::move(up);
  printf("%d %d\n", *std::get<0>(uq), (int)(std::get<0>(up) == nullptr));
  printf("%d\n", std::get<int>(uq));
  std::map<std::tuple<int, int>, int> m;
  m[{1, 2}] = 3;
  m[std::make_tuple(0, 5)] = 4;
  for (auto &[k, x] : m)
    printf("%d:%d ", std::get<0>(k), x);
  std::swap(u, v);
  printf("%d\n", std::get<1>(u));
  auto lt = [](const Pt &a, const Pt &b) {
    return std::tie(a.x, a.y) < std::tie(b.x, b.y);
  };
  printf("%d\n", (int)lt(Pt(1, 2), Pt(1, 3)));
  return 0;
}
