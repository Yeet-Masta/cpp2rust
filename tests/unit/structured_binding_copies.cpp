// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Structured bindings of copies, and of tuples in containers.
#include <any>
#include <cerrno>
#include <cfenv>
#include <charconv>
#include <iostream>
#include <memory>
#include <string>
#include <system_error>
#include <tuple>
#include <vector>
struct combined {
  std::vector<int> v;
  std::tuple<int, int> t;
  template <class... Args>
  combined(std::initializer_list<int> il, Args &&...args)
      : v(il), t(std::forward<Args>(args)...) {}
};
int main() {
  std::vector<bool> v{true, false};
  bool b = true;
  swap(v[1], b);
  std::cout << v[0] << v[1] << b;
  swap(b, v[0]);
  std::cout << v[0] << v[1] << b << '\n';
  std::any a;
  a.emplace<combined>({1, 2, 3}, 4, 5);
  auto &c = std::any_cast<combined &>(a);
  std::cout << c.v.size() << std::get<1>(c.t) << '\n';
  auto d = std::make_any<std::tuple<int, int>>(6, 7);
  std::cout << std::get<0>(std::any_cast<std::tuple<int, int>>(d)) << '\n';
  const auto &cat = std::system_category();
  std::cout << (cat.default_error_condition(-1).category() == cat)
            << (cat.default_error_condition(EDOM) ==
                std::errc::argument_out_of_domain)
            << '\n';
  char text[64];
  for (auto f : {std::chars_format(), std::chars_format::hex}) {
    auto r = std::to_chars(text, text + 64, 1e5, f);
    std::cout << std::string(text, r.ptr) << ' ';
    r = std::to_chars(text, text + 64, 1.0625, f, -2);
    std::cout << std::string(text, r.ptr) << ' ';
    r = std::to_chars(text, text + 64, 1.4e-40f, std::chars_format::hex, 3);
    std::cout << std::string(text, r.ptr) << '\n';
  }
  std::fesetround(FE_UPWARD);
  double x = 0;
  const char *number = "0.1";
  std::from_chars(number, number + 3, x);
  std::cout << (std::fegetround() == FE_UPWARD);
  std::fesetround(FE_TONEAREST);
  std::cout << (x == 0.1) << '\n';
}
