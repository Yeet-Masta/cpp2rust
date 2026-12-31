// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <memory>
#include <variant>
struct N {
  double v;
};
struct M;
using E = std::variant<N, std::unique_ptr<M>>;
struct M {
  E l;
};
int main() {
  E e = std::make_unique<M>(M{N{2}});
  E f = std::move(e);
  e = N{3};
  std::cout << std::get<0>(std::get<1>(f)->l).v << std::get<0>(e).v << '\n';
}
