// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c++20

#include <functional>
#include <iostream>
#include <memory>
struct S {
  int v;
  int add(int a, int b) const { return v + a * b; }
};
int main() {
  auto c = std::bind_front(
      [](int a, int b, int c) { return a * 100 + b * 10 + c; }, 2, 3);
  std::cout << c(1) << '\n';
  S s{5};
  auto m = std::bind_front(&S::add, &s, 2);
  std::cout << m(3) << '\n';
  auto u = std::bind_front(
      [](const std::unique_ptr<int> &p, int x) { return *p + x; },
      std::make_unique<int>(4));
  std::cout << u(3) << '\n';
  auto copy = c;
  std::cout << copy(9) << std::move(copy)(8) << '\n';
}
