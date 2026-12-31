// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <memory>
#include <mutex>
#include <optional>
#include <string>
#include <vector>
struct N {
  std::optional<std::unique_ptr<int>> p;
  std::vector<std::optional<std::string>> v;
};
int main() {
  using U = std::optional<std::unique_ptr<int>>;
  static_assert(!std::is_copy_constructible_v<U>);
  static_assert(!std::is_copy_assignable_v<U>);
  static_assert(std::is_move_constructible_v<U>);
  static_assert(!std::is_move_constructible_v<std::optional<std::mutex>>);
  static_assert(!std::is_copy_constructible_v<std::optional<std::mutex>>);
  static_assert(!std::is_copy_constructible_v<N>);
  N n;
  n.p = std::make_unique<int>(4);
  n.v.emplace_back("s");
  n.v.emplace_back();
  N m = std::move(n);
  std::cout << **m.p << *m.v[0] << m.v[1].has_value() << '\n';
  m.p = {};
  m.p = std::nullopt;
  std::optional<std::mutex> mu;
  mu.emplace();
  mu->lock();
  mu->unlock();
  std::cout << m.p.has_value() << mu.has_value() << '\n';
  std::optional<const int> c = 3;
  auto d = c;
  std::cout << *d << '\n';
}
