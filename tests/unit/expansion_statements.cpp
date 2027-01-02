// ADDITIONAL_COMPILE_FLAGS: -std=c++26
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Expansion statements.
#include <array>
#include <iostream>
#include <string>
#include <tuple>
struct P {
  int a;
  std::string b;
  double c;
};
int main() {
  std::tuple<int, long, unsigned> t = {1, 2L, 3U};
  long l = 0;
  template for (auto &&x : t) l += x;
  std::cout << l << '\n';
  template for (auto &x : t) {
    x *= 2;
    std::cout << x << ' ';
  }
  std::cout << std::get<1>(t) << '\n';
  P p{4, "five", 6.5};
  template for (auto &m : p) std::cout << m << ' ';
  template for (const auto &m : {1, 2.5, "x"}) std::cout << m << ' ';
  template for (auto x : t) {
    if (x == 4)
      break;
    std::cout << sizeof x << ' ';
  }
  template for (auto x : {1, 2, 3, 4}) {
    if (x == 2)
      continue;
    switch (x) {
    case 3:
      break;
    default:
      std::cout << 'd';
    }
    template for (auto y : {10, 20, 30}) {
      if (y == 20 && x == 3)
        break;
      std::cout << [&] { return x + y; }() << ' ';
    }
  }
  std::cout << '\n';
}
