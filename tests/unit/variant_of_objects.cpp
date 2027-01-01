// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Changes of the alternative, which are in a union.
#include <cstdio>
#include <memory>
#include <string>
#include <variant>
#include <vector>
struct A {
  std::string s;
  int k;
};
struct B {
  std::string s;
  std::vector<int> v;
};
struct T {
  T(int i) {
    if (i)
      throw i;
  }
  T(const T &) { throw 2; }
};
using V = std::variant<int, A, B, std::string, double>;
static void show(const V &v) {
  std::visit(
      [](auto &x) {
        using X = std::decay_t<decltype(x)>;
        if constexpr (std::is_same_v<X, A>)
          printf("A %s %d\n", x.s.c_str(), x.k);
        else if constexpr (std::is_same_v<X, B>)
          printf("B %s %zu\n", x.s.c_str(), x.v.size());
        else if constexpr (std::is_same_v<X, std::string>)
          printf("s %s\n", x.c_str());
        else
          printf("n %g\n", (double)x);
      },
      v);
}
int main() {
  V v;
  show(v);
  v = A{"a", 1};
  show(v);
  V w = v;
  std::get<A>(w).s += "b";
  show(w);
  show(v);
  v = B{"bb", {1, 2}};
  show(v);
  std::swap(v, w);
  show(v);
  show(w);
  w = "str";
  show(w);
  w = v;
  show(w);
  v = 2.5;
  show(v);
  v.swap(w);
  show(v);
  show(w);
  std::vector<V> all{1, A{"x", 2}, std::string("y"), B{"z", {}}, 3.0};
  for (auto &x : all)
    show(x);
  all.erase(all.begin() + 1);
  for (auto &x : all)
    show(x);
  std::variant<std::monostate, T, std::unique_ptr<int>> t;
  try {
    t.emplace<1>(3);
  } catch (int i) {
    printf("%d %d %zu\n", i, t.valueless_by_exception(), t.index());
  }
  t = std::make_unique<int>(4);
  printf("%d\n", *std::get<2>(t));
  auto u = std::move(t);
  printf("%zu %d\n", u.index(), std::get<2>(t) == nullptr);
  static_assert(sizeof(std::variant<int, char>) == 8 &&
                std::is_trivially_copyable_v<std::variant<int, char>>);
}
