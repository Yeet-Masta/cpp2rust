// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c++23

#include <iostream>
#include <type_traits>

constexpr int where(int n) {
  if consteval {
    return n;
  } else {
    return -n;
  }
}
constexpr int nested(int n) { return where(n) + 1; }
consteval int always(int n) {
  if (std::is_constant_evaluated())
    return n * 10;
  return 0;
}
int main() {
  constexpr int k = where(3), k2 = nested(3);
  int r = 3;
  std::cout << k << k2 << where(r) << nested(r) << always(2) << '\n';
}
