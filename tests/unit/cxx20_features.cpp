// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <concepts>
#include <cstdio>
#include <numeric>
#include <optional>
#include <span>
#include <vector>
template <class T>
concept Num = std::integral<T> || std::floating_point<T>;
template <Num T> T add(T a, T b) { return a + b; }
auto lam(auto x) { return x + 1; }
struct V {
  int a, b;
  auto operator<=>(const V &) const = default;
};
int total(std::span<const int> s) {
  return std::accumulate(s.begin(), s.end(), 0);
}
consteval int sq(int x) { return x * x; }
constinit int gg = sq(4);
enum class E { A, B };
int main() {
  using enum E;
  printf("%d %g %d\n", add(1, 2), add(1.5, 2.0), lam(3));
  V x{1, 2}, y{1, 3};
  printf("%d %d\n", x < y, x == y);
  std::vector<int> v{1, 2, 3};
  printf("%d %d\n", total(v), gg);
  E e = B;
  printf("%d\n", e == A);
  if (std::optional<int> o = 4; o && *o > 3)
    printf("o\n");
  struct D {
    int i = 1, j = 2;
  };
  D d{.j = 5};
  printf("%d%d\n", d.i, d.j);
  for (int s = 0; int q : v) {
    s += q;
    printf("%d ", s);
  }
  printf("\n");
}
