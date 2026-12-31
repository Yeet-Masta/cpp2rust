// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <expected>
#include <iostream>
#include <memory>
#include <string>
#include <vector>
struct Noisy {
  std::string n;
  explicit Noisy(std::string s) : n(std::move(s)) {
    std::cout << "+" << n << " ";
  }
  Noisy(const Noisy &o) : n(o.n) { std::cout << "c" << n << " "; }
  Noisy(Noisy &&o) noexcept : n(std::move(o.n)) {
    std::cout << "m" << n << " ";
  }
  Noisy &operator=(const Noisy &) = default;
  Noisy &operator=(Noisy &&) noexcept = default;
  ~Noisy() { std::cout << "-" << n << " "; }
};
using R = std::expected<Noisy, std::string>;
static R make(int i) {
  if (i < 0)
    return std::unexpected("negative");
  return R(std::in_place, "n" + std::to_string(i));
}
struct ParseError {
  int pos;
  std::string what;
  bool operator==(const ParseError &) const = default;
};
static std::expected<double, ParseError> number(const std::string &s) {
  try {
    size_t n = 0;
    double d = std::stod(s, &n);
    if (n != s.size())
      return std::unexpected(ParseError{(int)n, "trailing"});
    return d;
  } catch (const std::invalid_argument &) {
    return std::unexpected<ParseError>(std::in_place, 0, "not a number");
  }
}
static std::expected<double, ParseError> divide(double a, double b) {
  if (b == 0)
    return std::unexpected(ParseError{-1, "zero"});
  return a / b;
}
int main() {
  {
    R a = make(1), b = make(-1);
    std::cout << a->n << " " << b.error() << "\n";
    swap(a, b);
    std::cout << "| " << b->n << " " << a.error() << "\n";
    a = b;
    b = std::unexpected("gone");
    std::cout << "| " << (*a).n << " " << b.error_or("none") << " "
              << a.error_or("none") << "\n";
    a = Noisy("fresh");
    std::cout << "| ";
  }
  std::cout << "\n";
  for (auto s : {"1.5", "2x", "zz", "0"}) {
    auto r = number(s)
                 .and_then([](double d) { return divide(3, d); })
                 .transform([](double d) { return d + 1; })
                 .transform_error([](ParseError e) {
                   return e.what + "@" + std::to_string(e.pos);
                 });
    if (r)
      std::cout << *r << "\n";
    else
      std::cout << r.error() << "\n";
  }
  auto fixed = number("q").or_else(
      [](const ParseError &e) -> std::expected<double, int> {
        return e.pos + 0.5;
      });
  std::cout << fixed.value() << "\n";
  std::expected<std::unique_ptr<int>, int> p = std::make_unique<int>(4);
  auto q = std::move(p);
  std::cout << **q << " " << (p.value() == nullptr) << "\n";
  std::unique_ptr<int> taken = std::move(q).value();
  std::cout << *taken << "\n";
  std::expected<void, std::string> v;
  std::cout << v.has_value();
  v = std::unexpected("oops");
  std::cout << v.has_value() << v.error()
            << (v == std::unexpected(std::string("oops")));
  v.emplace();
  std::cout << bool(v) << "\n";
  int calls = 0;
  auto w = v.and_then([&]() -> std::expected<int, std::string> {
              ++calls;
              return 9;
            }).transform([&](int x) { calls += x; });
  std::cout << w.has_value() << calls << "\n";
  std::expected<long, std::string> widened =
      std::expected<int, const char *>(5);
  std::expected<long, std::string> widened2 =
      std::expected<int, const char *>(std::unexpect, "e");
  std::cout << (widened == 5L) << (widened == widened2)
            << (widened2 == std::unexpected(std::string("e")))
            << (widened != 6L) << "\n";
  try {
    number("w").value();
  } catch (const std::bad_expected_access<ParseError> &e) {
    std::cout << e.error().what << "|" << e.what() << "\n";
  }
  try {
    std::expected<void, int>(std::unexpect, 3).value();
  } catch (const std::bad_expected_access<void> &e) {
    std::cout << e.what() << "\n";
  }
  std::expected<std::vector<int>, int> list(std::in_place, {1, 2, 3});
  std::cout << list->size() << " " << list.value_or(std::vector<int>{}).back()
            << "\n";
  std::expected<bool, int> flag = false;
  std::cout << flag.has_value() << *flag << "\n";
}
