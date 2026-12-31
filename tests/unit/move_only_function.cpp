// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <functional>
#include <iostream>
#include <memory>
#include <string>
#include <utility>
enum class Color : unsigned char { Red = 3 };
enum Plain { P = -2 };
struct Quals {
  int operator()() & { return 1; }
  int operator()() const & { return 2; }
  int operator()() && { return 3; }
};
struct Loud {
  Loud() {}
  Loud(Loud &&) {}
  ~Loud() { std::cout << "~"; }
  int operator()(int x) const { return x; }
};
static int twice(int x) noexcept { return 2 * x; }
struct Obj {
  int v;
  int get(int d) const { return v + d; }
};
int main() {
  std::move_only_function<int()> f = [p = std::make_unique<int>(8)] {
    return ++*p;
  };
  std::cout << f() << f() << '\n';
  auto g = std::move(f);
  std::cout << static_cast<bool>(f) << static_cast<bool>(g) << (f == nullptr)
            << (g != nullptr) << '\n';
  std::cout << std::move_only_function<int()>(Quals{})()
            << std::move_only_function<int() const>(Quals{})()
            << std::move_only_function<int() &&>(Quals{})() << '\n';
  std::move_only_function<int(int) const noexcept> h = twice;
  std::cout << h(4) << '\n';
  int (*none)(int) = nullptr;
  std::move_only_function<int(int)> n = none;
  std::cout << !n << '\n';
  n = &twice;
  std::cout << n(5) << '\n';
  std::move_only_function<int(const Obj &, int)> m = &Obj::get;
  std::cout << m(Obj{4}, 3) << '\n';
  {
    std::move_only_function<int(int)> l{std::in_place_type<Loud>};
    std::cout << l(2);
    l = nullptr;
    std::cout << '\n';
  }
  std::move_only_function<void(std::string)> v = [](std::string s) {
    std::cout << s << '\n';
    return 1;
  };
  v("text");
  std::cout << +std::to_underlying(Color::Red) << std::to_underlying(P) << '\n';
}
