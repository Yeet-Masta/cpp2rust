// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Operators with explicit object parameters, also of classes of lambdas.

#include <cstdio>
#include <memory>
#include <string>
#include <variant>
#include <vector>
template <typename... Ts> struct overload : Ts... {
  using Ts::operator()...;
};
struct Tree {
  int value;
  std::vector<std::variant<int, Tree *>> nodes;
};
int sum(const std::variant<int, Tree *> &node) {
  auto visitor = overload{[](int leaf) { return leaf; },
                          [](this auto const &self, Tree *tree) -> int {
                            int total = tree->value;
                            for (const auto &child : tree->nodes)
                              total += child.index() == 0
                                           ? self(std::get<0>(child))
                                           : self(std::get<1>(child));
                            return total;
                          }};
  return node.index() == 0 ? visitor(std::get<0>(node))
                           : visitor(std::get<1>(node));
}
struct A {
  int v;
  A(int v) : v(v) {}
  A &operator=(const A &o) {
    v = o.v + 5;
    return *this;
  }
  A &operator=(A &&o) {
    v = o.v + 10;
    o.v = -1;
    return *this;
  }
};
struct S {
  A a;
  S &operator=(this S &, const S &) = default;
  S &operator=(this S &, S &&) = default;
};
struct W {
  int w;
  W &operator=(this W &self, const W &o) {
    self.w = o.w * 2;
    return self;
  }
  W &operator+=(this W &self, int n) {
    self.w += n;
    return self;
  }
  bool operator==(this const W &a, const W &b) { return a.w == b.w; }
  int operator[](this const W &a, int i) { return a.w + i; }
};
int main() {
  Tree inner{5, {1, 2}};
  Tree outer{10, {&inner, 3}};
  printf("%d\n", sum(&outer));
  S s0{0}, s1{5};
  s0 = s1;
  printf("%d %d\n", s0.a.v, s1.a.v);
  s0 = S{5};
  printf("%d\n", s0.a.v);
  s0 = static_cast<S &&>(s1);
  printf("%d %d\n", s0.a.v, s1.a.v);
  W a{1}, b{4};
  a = b;
  a += 3;
  printf("%d %d %d\n", a.w, a == b, a[2]);
  auto fact = [](this auto self, int n) -> int {
    return n < 2 ? 1 : n * self(n - 1);
  };
  printf("%d\n", fact(5));
}
