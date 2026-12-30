// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
template <class P> struct View {
  struct It {
    int cur;
    It(int c) : cur(c) {}
    friend bool operator==(const It &x, const It &y) { return x.cur == y.cur; }
  };
  P p;
  It begin() { return It(1); }
  It end() { return It(1); }
};
int main() {
  auto l1 = [](int x) { return x % 2; };
  auto l2 = [](int x) { return x % 2; };
  View<decltype(l1)> a{l1};
  View<decltype(l2)> b{l2};
  printf("%d %d\n", a.begin() == a.end(), b.begin() == b.end());
}
