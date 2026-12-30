// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <any>
#include <array>
#include <bitset>
#include <cstdio>
#include <cstdlib>
#include <exception>
#include <functional>
#include <map>
#include <new>
#include <optional>
#include <stdexcept>
#include <string>
#include <typeinfo>
#include <unordered_map>
#include <variant>
#include <vector>
template <class E, class F> void expect(const char *n, F f) {
  try {
    f();
    printf("%s: none\n", n);
  } catch (const E &) {
    printf("%s: ok\n", n);
  } catch (const std::exception &) {
    printf("%s: other\n", n);
  }
}
struct B {
  virtual ~B() {}
};
struct D : B {};
int main() {
  std::vector<int> v{1};
  std::string s = "ab";
  std::map<int, int> m;
  const std::map<std::string, int> cm;
  std::array<int, 2> a{};
  std::unordered_map<int, int> um;
  expect<std::out_of_range>("vector::at", [&] { v.at(3) = 1; });
  expect<std::out_of_range>("string::at", [&] { s.at(3) = 'c'; });
  expect<std::out_of_range>("map::at", [&] { m.at(3) = 1; });
  expect<std::out_of_range>("const map::at",
                            [&] { printf("%d\n", cm.at("x")); });
  expect<std::out_of_range>("umap::at", [&] { um.at(3); });
  expect<std::out_of_range>("array::at", [&] { a.at(5) = 1; });
  expect<std::out_of_range>("substr", [&] { s.substr(4); });
  expect<std::out_of_range>("string::erase", [&] { s.erase(9); });
  expect<std::out_of_range>("string::insert", [&] { s.insert(9, "x"); });
  expect<std::out_of_range>("string::replace", [&] { s.replace(9, 1, "x"); });
  expect<std::out_of_range>("string::compare", [&] { s.compare(9, 1, "x"); });
  expect<std::invalid_argument>("stoi", [&] { std::stoi("zz"); });
  expect<std::out_of_range>("stoi range", [&] { std::stoi("99999999999"); });
  expect<std::invalid_argument>("stod", [&] { std::stod("zz"); });
  expect<std::invalid_argument>("stoul", [&] { std::stoul(""); });
  expect<std::out_of_range>("stoull",
                            [&] { std::stoull("99999999999999999999999"); });
  expect<std::bad_optional_access>("optional", [&] {
    std::optional<int> o;
    o.value();
  });
  expect<std::bad_variant_access>("variant", [&] {
    std::variant<int, char> x;
    std::get<char>(x);
  });
  expect<std::bad_any_cast>("any", [&] {
    std::any x = 3;
    std::any_cast<char>(x);
  });
  expect<std::bad_function_call>("function", [&] {
    std::function<void()> f;
    f();
  });
  expect<std::bad_cast>("dynamic_cast", [&] {
    B b;
    B &r = b;
    dynamic_cast<D &>(r);
  });
  expect<std::length_error>("reserve", [&] { v.reserve(v.max_size() + 1); });
  expect<std::bad_alloc>("bad_alloc", [&] { throw std::bad_alloc(); });
  printf("%d %d\n", std::stoi("12"), v.at(0));
  try {
    v.at(7);
  } catch (std::exception &e) {
    printf("%s\n", e.what());
  }
  try {
    std::stoi("q");
  } catch (std::exception &e) {
    printf("%s\n", e.what());
  }
}
