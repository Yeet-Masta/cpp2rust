// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <any>
#include <cstdio>
#include <optional>
#include <string>
#include <variant>
struct P {
  int x, y;
  P(int x, int y) : x(x), y(y) {}
};
int main() {
  std::optional<P> o(std::in_place, 1, 2);
  std::variant<int, P> v(std::in_place_type<P>, 3, 4),
      w(std::in_place_index<1>, 5, 6);
  std::any a(std::in_place_type<P>, 7, 8);
  auto b = std::make_any<P>(9, 10);
  printf("%d %d %d %d %d\n", o->x, std::get<P>(v).y, std::get<1>(w).x,
         std::any_cast<P &>(a).y, std::any_cast<P>(&b)->x);
}
