// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Values of optional, variant, and expected in constant expressions.
#include <cstdio>
#include <expected>
#include <optional>
#include <stdexcept>
#include <string>
#include <variant>

static void constant_optional() {
  constexpr std::optional<int> o = 3;
  static_assert(*o == 3 && o.has_value());
  constexpr std::optional<int> n;
  static_assert(!n);
  printf("%d\n", o.value());
}

static void constant_variant() {
  constexpr std::variant<int, double> v = 2.5;
  static_assert(std::get<1>(v) == 2.5 && v.index() == 1);
  printf("%g\n", std::get<double>(v));
}

static void constant_expected() {
  constexpr std::expected<int, int> e = 5;
  static_assert(e.value() == 5);
  constexpr std::expected<int, int> u = std::unexpected(2);
  static_assert(u.error() == 2);
  printf("%d\n", *e);
}

static void assigned_expected() {
  std::expected<int, std::string> e = std::unexpected("x");
  printf("%d %s\n", e.has_value(), e.error().c_str());
  e = 5;
  printf("%d\n", *e);
  e = std::unexpected("yy");
  printf("%d\n", e.value_or(7));
  constexpr auto t = [] {
    std::expected<int, int> e(1);
    e = std::unexpected(3);
    return e.error();
  }();
  static_assert(t == 3);
  printf("%d\n", t);
  swap(e, e);
  printf("%d\n",
         e.transform_error([](auto s) { return s.size(); }).error() == 2);
}

static void monadic_optional() {
  std::optional<std::string> o("ab");
  auto r = o.and_then([](auto &s) { return std::optional<size_t>(s.size()); })
               .transform([](auto n) { return n * 2; })
               .or_else([] { return std::optional<size_t>(1); });
  printf("%zu\n", *r);
}

int main() {
  constant_optional();
  constant_variant();
  constant_expected();
  assigned_expected();
  monadic_optional();
}
