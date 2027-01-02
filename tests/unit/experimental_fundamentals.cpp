// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The headers of the library fundamentals extensions.
#include <experimental/array>
#include <experimental/numeric>
#include <experimental/optional>
#include <experimental/propagate_const>
#include <experimental/scope>
#include <iostream>
#include <memory>
#include <string>
struct S {
  int n = 3;
  int get() { return n; }
  int get() const { return -n; }
};
int main() {
  std::experimental::optional<std::string> o, p = std::string("hi");
  std::cout << bool(o) << *p << p->size() << o.value_or("none") << '\n';
  o = p;
  std::cout << (o == p) << '\n';
  p = std::experimental::nullopt;
  std::cout << (o != p) << bool(p) << '\n';
  auto a = std::experimental::make_array(1, 2, 3);
  std::cout << a.size() << a[2] << std::experimental::gcd(12, 18)
            << std::experimental::lcm(4, 6) << '\n';
  std::experimental::propagate_const<std::unique_ptr<S>> q(
      std::make_unique<S>());
  const auto &cq = q;
  std::cout << q->get() << cq->get() << '\n';
  {
    std::experimental::scope_exit e([] { std::cout << "exit\n"; });
    std::cout << "body\n";
  }
}
