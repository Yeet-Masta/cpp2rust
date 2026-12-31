// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <iostream>
#include <variant>
int main() {
  std::variant<int, double> a = 1, b = 2.5, c = 3;
  std::cout << ((a <=> b) < 0) << ((c <=> a) > 0) << (a <= c) << (b == b)
            << '\n';
  auto r = std::visit<long>([](auto x) { return x * 2; }, c);
  std::cout << r << '\n';
  static_assert(std::is_same_v<decltype(a <=> b), std::partial_ordering>);
}
