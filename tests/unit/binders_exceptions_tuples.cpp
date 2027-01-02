// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Binders, exception pointers, tuples, smart pointers, and bitsets.
#include <bitset>
#include <compare>
#include <exception>
#include <functional>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <tuple>
#include <unordered_set>
#include <utility>
#include <variant>
struct Adder {
  int n;
  int operator()(int a) { return a + n++; }
  int operator()(int a) const { return a - n; }
};
struct Member {
  int value;
  int twice() const { return value * 2; }
};
static long three(int a, int b, int c) { return a * 100 + b * 10 + c; }
static void binders() {
  using namespace std::placeholders;
  auto f = std::bind<long>(three, _2, 5, _1);
  std::cout << f(1, 2) << ' ' << std::bind<int>(three, 1, _1, 3)(7) << '\n';
  auto g = std::bind(Adder{10}, _1);
  const auto h = g;
  std::cout << g(1) << g(1) << h(1) << '\n';
  std::bind<void>(three, 1, 2, 3)();
  auto nested = std::bind(three, std::bind(&Member::twice, _1), _2, _2);
  std::cout << nested(Member{4}, 6) << '\n';
  auto no = std::not_fn([](int a, int b) { return a < b; });
  std::cout << no(1, 2) << std::as_const(no)(2, 1) << '\n';
}
static void exceptions() {
  auto p = std::make_exception_ptr(3),
       q = std::make_exception_ptr(std::string("text"));
  std::exception_ptr r = std::move(p);
  std::cout << (p == nullptr) << (r != nullptr) << '\n';
  swap(r, q);
  try {
    std::rethrow_exception(r);
  } catch (const std::string &s) {
    std::cout << s << '\n';
  }
  try {
    throw &Member::value;
  } catch (int Member::*m) {
    std::cout << Member{8}.*m << '\n';
  }
  try {
    throw &Member::twice;
  } catch (int (Member::*m)() const) {
    std::cout << (Member{8}.*m)() << '\n';
  }
  try {
    try {
      throw 1;
    } catch (...) {
      std::throw_with_nested(std::runtime_error("outer"));
    }
  } catch (const std::exception &e) {
    std::cout << e.what();
    try {
      std::rethrow_if_nested(e);
    } catch (int i) {
      std::cout << i << '\n';
    }
  }
  auto old = std::set_terminate([] {});
  std::cout << (std::get_terminate() != old) << '\n';
  std::set_terminate(old);
}
static void tuples() {
  std::tuple<int, std::string> t(std::pair<short, const char *>(2, "two"));
  t = std::make_pair(3, std::string("three"));
  std::cout << std::get<0>(t) << std::get<1>(t) << '\n';
  std::tuple<long, std::string> u(t);
  std::cout << (t == u) << (t < u) << ((t <=> u) == 0) << '\n';
  int a = 1, b = 2;
  std::tie(a, b) = std::make_tuple(b, a);
  std::cout << a << b
            << std::tuple_size_v<decltype(std::tuple_cat(t, u))> << '\n';
}
static void pointers() {
  auto a = std::make_unique<int>(1);
  std::unique_ptr<int> n;
  std::cout << (a != nullptr) << (n == nullptr) << (n < a) << ((a <=> n) > 0)
            << '\n';
  std::unordered_set<std::unique_ptr<int>> s;
  s.insert(std::move(a));
  std::cout << s.size() << s.count(nullptr) << '\n';
  auto arr = std::allocate_shared<int[]>(std::allocator<int>(), 3, 7);
  auto fixed = std::make_shared<std::string[2]>("x");
  std::cout << arr[2] << fixed[1] << arr.use_count() << '\n';
}
static void others() {
  std::stringstream s("10110x");
  std::bitset<4> bits;
  s >> bits;
  std::cout << bits << ' ' << char(s.peek()) << (bits >> 1)
            << bits.to_string('.', '#') << '\n';
  auto order = 1.5 <=> 2.5;
  std::cout << (0 > order) << (0 < order) << ((0 <=> order) > 0)
            << std::is_lt(order) << '\n';
  std::variant<int, std::string> v = "abc";
  std::cout << v.index() << std::hash<std::variant<int, std::string>>()(v) % 1
            << '\n';
}
int main() {
  binders();
  exceptions();
  tuples();
  pointers();
  others();
}
