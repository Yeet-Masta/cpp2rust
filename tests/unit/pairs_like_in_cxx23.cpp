// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Constant pairs of classes with constant assignments.
#include <cstdio>
#include <tuple>
#include <utility>
#include <vector>
// assignment and construction through constant pairs
struct A {
  int n = 1;
};
struct B {
  mutable int v = 0;
  B() = default;
  B(const A &&a) : v(a.n + 10) {}
  const B &operator=(const A &a) const {
    v = a.n;
    return *this;
  }
  const B &operator=(A &&a) const {
    v = a.n + 1;
    return *this;
  }
  const B &operator=(const B &o) const {
    v = o.v + 100;
    return *this;
  }
};
struct Row {
  int key, value;
};
int main() {
  const std::pair<A, A> a{{5}, {6}};
  const std::pair<B, B> b;
  b = a;
  printf("%d %d\n", b.first.v, b.second.v);
  b = std::pair<A, A>{{7}, {8}};
  printf("%d %d\n", b.first.v, b.second.v);
  std::pair<B, B> c;
  b = c;
  printf("%d %d\n", b.first.v, b.second.v);
  std::pair<B, int> d = std::move(*new const std::pair<A, int>{{3}, 4});
  printf("%d %d\n", d.first.v, d.second);
  std::vector<Row> rows{{1, 2}, {3, 4}};
  for (auto r :
       std::vector<std::pair<int &, int &>>{{rows[0].key, rows[1].key}}) {
    const auto &k = r;
    k = std::pair<int, int>(k.second, k.first);
  }
  printf("%d %d\n", rows[0].key, rows[1].key);
}
