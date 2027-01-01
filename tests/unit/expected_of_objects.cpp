// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Changes between the value and the error, which are in a union.
#include <cstdio>
#include <expected>
#include <string>
struct N {
  std::string n;
  explicit N(std::string s) : n(std::move(s)) {}
  N(const N &o) : n(o.n) {}
  N(N &&o) noexcept : n(std::move(o.n)) {}
  N &operator=(const N &) = default;
  N &operator=(N &&) noexcept = default;
  ~N() { printf("-%s\n", n.c_str()); }
};
using R = std::expected<N, std::string>;
static R make(int i) {
  if (i < 0)
    return std::unexpected("neg");
  return R(std::in_place, "n1");
}
int main() {
  puts("A");
  {
    R a = make(1);
    a = N("fresh");
    printf("%s\n", a->n.c_str());
  }
  puts("B");
  {
    R a = make(-1), b = make(1);
    a = b;
    a = N("fresh");
    printf("%s\n", a->n.c_str());
  }
  puts("C");
  {
    R a = make(1), b = make(-1);
    swap(a, b);
    printf("%s\n", b->n.c_str());
    b = N("fresh");
    printf("%s\n", b->n.c_str());
  }
  puts("D");
  {
    std::string s = "abc";
    N n(s);
    n = N("fresh");
    printf("%s\n", n.n.c_str());
  }
}
