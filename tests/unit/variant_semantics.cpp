// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <memory>
#include <mutex>
#include <string>
#include <type_traits>
#include <unordered_set>
#include <variant>
#include <vector>
struct T {
  std::string n;
  static std::string log;
  T(const char *s) : n(s) { log += "c"; }
  T(const T &o) : n(o.n) { log += "C"; }
  T(T &&o) noexcept : n(std::move(o.n)) { log += "M"; }
  T &operator=(const T &o) {
    n = o.n;
    log += "=";
    return *this;
  }
  T &operator=(T &&o) noexcept {
    n = std::move(o.n);
    log += "~";
    return *this;
  }
  ~T() { log += "d"; }
};
std::string T::log;
struct Bad {
  Bad() = default;
  Bad(int) { throw 5; }
  Bad(const Bad &) { throw 6; }
  Bad(Bad &&) {}
  Bad &operator=(const Bad &) = default;
};
void show(const char *w) {
  std::cout << w << ' ' << T::log << '\n';
  T::log.clear();
}
int main() {
  using V = std::variant<int, T>;
  {
    V a(1), b(T("x"));
    show("init");
    a = b;
    show("copy");
    b = std::move(a);
    show("move");
    a = T("q");
    show("conv");
    a = "z";
    show("lit");
    V c(3);
    swap(a, c);
    show("swap");
    std::cout << a.index() << std::get<T>(c).n << '\n';
    swap(b, c);
    show("swap2");
    c.emplace<1>("e");
    show("emplace");
  }
  show("end");
  std::variant<int, Bad> v;
  try {
    v.emplace<1>(3);
  } catch (int e) {
    std::cout << e << v.valueless_by_exception()
              << (v.index() == std::variant_npos) << '\n';
  }
  try {
    std::visit([](auto &) {}, v);
  } catch (const std::bad_variant_access &) {
    std::cout << "bad\n";
  }
  auto w = v;
  std::cout << w.valueless_by_exception() << '\n';
  v = 4;
  std::cout << std::get<0>(v) << '\n';
  static_assert(
      !std::is_copy_constructible_v<std::variant<int, std::unique_ptr<int>>>);
  static_assert(
      std::is_move_constructible_v<std::variant<int, std::unique_ptr<int>>>);
  static_assert(!std::is_copy_assignable_v<std::variant<std::unique_ptr<int>>>);
  static_assert(!std::is_move_constructible_v<std::variant<std::mutex>>);
  static_assert(
      std::is_nothrow_move_constructible_v<std::variant<int, std::string>>);
  static_assert(!std::is_default_constructible_v<std::variant<T>>);
  static_assert(!std::is_constructible_v<std::variant<int>, std::string>);
  static_assert(!std::is_default_constructible_v<std::hash<std::variant<T>>>);
  static_assert(
      std::is_same_v<decltype(std::variant<bool, std::string>("s").index()),
                     size_t>);
  std::variant<int, std::string> p = 5, q = "abc";
  std::cout << (p < q) << (p == q) << (p != q) << (q > p) << (q <= q)
            << (p >= q) << q.index() << '\n';
  q = {};
  std::cout << q.index() << '\n';
  std::variant<std::vector<int>, int> l(std::in_place_index<0>, {1, 2, 3});
  l.emplace<std::vector<int>>({4, 5}, std::allocator<int>());
  std::cout << std::get<0>(l).size() << '\n';
  std::unordered_set<std::variant<int, std::string>> hs{1, "a", 1, "b", "a"};
  std::cout << hs.size() << '\n';
  std::variant<std::monostate, std::mutex> m;
  m.emplace<std::mutex>();
  std::cout << m.index() << (std::monostate{} <= std::monostate{}) << '\n';
}
