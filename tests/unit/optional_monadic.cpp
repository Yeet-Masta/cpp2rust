// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <charconv>
#include <iostream>
#include <memory>
#include <optional>
#include <string>
std::optional<int> parse(const std::string &s) {
  int v = 0;
  auto [p, ec] = std::from_chars(s.data(), s.data() + s.size(), v);
  if (ec != std::errc() || p != s.data() + s.size())
    return std::nullopt;
  return v;
}
struct Pinned {
  int v;
  Pinned(int x) : v(x) {}
  Pinned(Pinned &&) = delete;
};
struct M {
  int k;
  int get() const { return k; }
};
int main() {
  for (std::string s : {"12", "x", "-7"}) {
    auto r = parse(s)
                 .and_then([](int i) {
                   return i > 0 ? std::optional<double>(i / 8.0) : std::nullopt;
                 })
                 .transform([](double d) { return std::to_string(d); })
                 .or_else([] { return std::optional<std::string>("none"); });
    std::cout << *r << '\n';
  }
  std::optional<std::unique_ptr<int>> p = std::make_unique<int>(4);
  auto q =
      std::move(p).transform([](std::unique_ptr<int> u) { return *u + 1; });
  std::cout << *q << '\n';
  auto pin = q.transform([](int i) { return Pinned(i); });
  std::cout << pin->v << '\n';
  const std::optional<M> m = M{8};
  std::cout << m.transform(&M::get).value()
            << *m.transform([](const M &x) { return x.k; }) << '\n';
  std::cout
      << std::optional<int>().or_else([] { return std::optional(3); }).value()
      << '\n';
}
