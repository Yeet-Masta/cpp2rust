// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// std::experimental::any.
#include <experimental/any>
#include <iostream>
#include <memory>
#include <tuple>
struct W {
  std::experimental::any a;
};
int main() {
  std::experimental::any a, b = 4;
  std::cout << a.empty() << b.empty() << std::experimental::any_cast<int>(b)
            << '\n';
  std::tuple<std::experimental::any, int> t(std::allocator_arg,
                                            std::allocator<int>{});
  std::cout << std::get<0>(t).empty() << std::get<1>(t) << '\n';
}
