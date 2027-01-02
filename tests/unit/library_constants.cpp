// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Constants of library classes that are used as objects, and bind().
#include <cstdio>
#include <functional>
#include <limits>
#include <new>
#include <type_traits>
#include <utility>
struct MoveOnly {
  int i = 0;
  MoveOnly() {}
  MoveOnly(MoveOnly &&r) : i(1) { r.i = -1; }
  MoveOnly(const MoveOnly &) = delete;
  int operator()() { return i; }
};
struct ConstOnly {
  int operator()(int x) const { return x + 1; }
};
struct Both {
  int operator()(int x) const { return x; }
  int operator()(int x) { return -x; }
};
struct Assign {
  Assign() = default;
  Assign(const Assign &) = delete;
  Assign &operator=(const Assign &) = default;
  Assign(Assign &&) = default;
  Assign &operator=(Assign &&) = default;
  int v = 3;
};
struct Derived : Assign {
  int w = 4;
};
int main() {
  using namespace std::placeholders;
  auto b = std::bind(MoveOnly());
  auto c(std::move(b));
  printf("%d %d\n", b(), c());
  auto n = std::bind(std::multiplies<int>(), _1,
                     std::bind(std::minus<int>(), 6, _2));
  printf("%d %d\n", n(5, 7), n(7, 5));
  const auto cb = std::bind(Both(), _1);
  auto mb = std::bind(Both(), 9);
  printf("%d %d %d\n", cb(4), mb(), std::bind(ConstOnly(), _1)(1));
  const bool *p = &std::integral_constant<bool, true>::value;
  const int *q = &std::integral_constant<int, 12>::value;
  const size_t &r = std::extent<int[7]>::value;
  printf("%d %d %zu\n", *p, *q, r);
  const long &neg = std::integral_constant<long, -3>::value;
  const char *letter = &std::integral_constant<char, 'x'>::value;
  const bool &same = std::is_same<int, long>::value;
  const double &eps = std::numeric_limits<double>::max();
  const int &digits = std::numeric_limits<int>::digits;
  printf("%ld %c %d %d %d\n", neg, *letter, same, eps > 1, digits);
  printf("%d\n", p == &std::true_type::value);
  char ch = 'c';
  operator delete(&ch, (void *)nullptr);
  operator delete[](&ch, (void *)nullptr);
  Assign a, d;
  a.v = 5;
  d = a;
  Derived e, f;
  e.v = 8;
  f = e;
  Derived g = std::move(f);
  printf("%d %d %d\n", d.v, g.v, g.w);
}
