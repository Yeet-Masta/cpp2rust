// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <iostream>
#include <memory>
#include <optional>
#include <string>
#include <unordered_set>
#include <vector>

struct Loud {
  int v;
  Loud(int x) : v(x) { std::cout << "ctor" << v << ' '; }
  Loud(const Loud &o) : v(o.v) { std::cout << "copy" << v << ' '; }
  Loud(Loud &&o) noexcept : v(o.v) {
    o.v = -1;
    std::cout << "move" << v << ' ';
  }
  Loud &operator=(const Loud &o) {
    v = o.v;
    std::cout << "copy=";
    return *this;
  }
  Loud &operator=(Loud &&o) noexcept {
    v = o.v;
    std::cout << "move=";
    return *this;
  }
  ~Loud() { std::cout << '~' << v << ' '; }
  auto operator<=>(const Loud &) const = default;
};
struct FromOptional {
  bool some;
  FromOptional(const std::optional<int> &o) : some(o) {}
};
template <class T, class U> constexpr bool conv = std::is_convertible_v<T, U>;
int main() {
  std::optional<int> a = 3, b, c = 5;
  std::optional<long> d = a;
  d = c;
  d = b;
  std::cout << a.has_value() << d.has_value() << (a < c) << (a > c) << (b < a)
            << (b <= b) << (a >= 3) << (3 != a) << (4 > a)
            << (b == std::nullopt) << (a != std::nullopt) << (b < 0) << (0 < b)
            << '\n';
  std::cout << ((a <=> c) < 0) << ((a <=> 3) == 0) << ((a <=> std::nullopt) > 0)
            << (std::optional<double>(1.5) < a) << '\n';
  std::optional<std::optional<int>> n(a), m;
  n = b;
  std::cout << n.has_value() << n->has_value() << m.has_value();
  m = std::nullopt;
  m.emplace();
  std::cout << m.has_value() << m->has_value() << '\n';
  std::optional<std::string> s("hi"), t(std::in_place, 3, 'x'),
      u(std::in_place, {'a', 'b'});
  s = "there";
  std::optional<std::string_view> sv = "view";
  std::optional<std::string> fromview(
      sv ? std::optional<std::string>(std::string(*sv)) : std::nullopt);
  std::cout << *s << *t << *u << *fromview << (s == "there") << s->size()
            << '\n';
  std::optional<bool> ob(a);
  std::cout << *ob << '\n';
  FromOptional fo(a);
  std::optional<FromOptional> of(b);
  std::cout << fo.some << of.has_value() << of->some << '\n';
  {
    std::optional<Loud> l(1);
    std::optional<Loud> k = l;
    k = std::move(l);
    l = std::nullopt;
    l = k;
    std::cout << (l == k) << (l < Loud(9));
    l.emplace(7);
    std::swap(l, k);
    std::cout << l->v << k->v;
    Loud w = *std::move(k);
    Loud x = std::move(l).value();
    Loud y = k.value_or(4);
    std::cout << '\n';
  }
  std::cout << '\n';
  std::vector<std::optional<std::unique_ptr<int>>> v;
  for (int i = 0; i < 5; ++i)
    v.push_back(std::make_unique<int>(i));
  v.emplace_back();
  int sum = 0;
  for (auto &e : v)
    sum += e ? **e : 100;
  std::cout << sum << '\n';
  static_assert(
      !std::is_copy_constructible_v<std::optional<std::unique_ptr<int>>>);
  static_assert(std::is_copy_constructible_v<std::optional<std::string>>);
  static_assert(!conv<std::optional<std::string>, std::optional<int>>);
  static_assert(!std::is_constructible_v<std::optional<int>, std::string>);
  static_assert(
      std::is_nothrow_move_constructible_v<std::optional<std::string>>);
  static_assert(std::three_way_comparable<std::optional<int>>);
  std::unordered_set<std::optional<int>> h{a, b, c, a};
  std::cout << h.size() << h.count(std::nullopt)
            << (std::hash<std::optional<int>>()(a) == std::hash<int>()(3))
            << '\n';
  try {
    std::cout << b.value();
  } catch (const std::bad_optional_access &e) {
    std::cout << e.what() << '\n';
  }
  auto mk = std::make_optional<std::vector<int>>({1, 2, 3});
  std::cout << mk->size() << std::make_optional(5).value()
            << std::make_optional<std::string>(2, 'z').value() << '\n';
}
