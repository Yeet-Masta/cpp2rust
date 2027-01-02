// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Classes whose copy assignment depends on a constraint.
#include <concepts>
#include <cstdio>
#include <ranges>
#include <utility>
struct S {
  int n = 4;
  S() = default;
  S(const S &o) : n(o.n + 1) {}
  S &operator=(const S &) = default;
};
template <class T> struct Box {
  T value;
  explicit Box(const T &v) : value(v) {}
  Box(const Box &) = default;
  Box(Box &&) = default;
  Box &operator=(const Box &)
    requires std::copyable<T>
  = default;
  Box &operator=(Box &&)
    requires std::movable<T>
  = default;
  Box &operator=(const Box &)
    requires(!std::copyable<T>)
  {
    puts("other");
    return *this;
  }
};
template <class T> struct Holder {
  Box<T> box;
  int k = 0;
};
int main() {
  Holder<S> a{Box<S>(S())}, b{Box<S>(S()), 5};
  b.box.value.n = 9;
  a = b;
  printf("%d %d\n", a.box.value.n, a.k);
  S obj;
  auto x = std::views::single(obj);
  auto y = x;
  y = x;
  printf("%d\n", (*y.begin()).n);
}
