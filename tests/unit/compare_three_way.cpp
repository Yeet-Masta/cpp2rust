// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <functional>
#include <iostream>
#include <set>
#include <string>
int main() {
  std::cout << (std::compare_three_way{}(1, 2) < 0)
            << (std::compare_three_way{}(std::string("b"), std::string("a")) >
                0)
            << '\n';
}
