// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects of a union that start with objects of the same type.
#include <cstdio>
#include <memory>
#include <string>
struct N {
  std::string n;
  explicit N(std::string s) : n(std::move(s)) {}
  N(N &&o) noexcept : n(std::move(o.n)) {}
  N &operator=(N &&) noexcept = default;
  ~N() {}
};
union U {
  char c;
  N v;
  std::string e;
  U() : c() {}
  ~U() {}
};
int main() {
  U u;
  std::construct_at(&u.e, "err");
  printf("%s\n", u.e.c_str());
  u.e.~basic_string();
  puts("1");
  std::construct_at(&u.v, N("v"));
  puts("2");
  printf("%s\n", u.v.n.c_str());
  u.v = N("w");
  printf("%s\n", u.v.n.c_str());
  u.v.~N();
  std::construct_at(&u.e, "err");
  printf("%s\n", u.e.c_str());
  u.e = "uu";
  printf("%s\n", u.e.c_str());
  u.e.~basic_string();
  new (&u.v) N("z");
  printf("%s\n", u.v.n.c_str());
  N m = std::move(u.v);
  printf("%s\n", m.n.c_str());
}
