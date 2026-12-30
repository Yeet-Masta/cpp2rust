#include <cstdio>
#include <memory>
#include <tuple>
struct E {
  int f() const { return 5; }
};
struct G {
  int g() const { return 6; }
};
int main() {
  std::tuple<int, E, G> t{3, E{}, G{}};
  auto [a, b, c] = t;
  std::get<0>(t)++;
  printf("%d %d %d %d %zu\n", a, b.f(), c.g(), std::get<0>(t),
         sizeof(std::unique_ptr<int>));
  std::tuple<E, int> u{E(), 8};
  printf("%d\n", std::get<1>(u) + std::get<E>(u).f());
  return 0;
}
