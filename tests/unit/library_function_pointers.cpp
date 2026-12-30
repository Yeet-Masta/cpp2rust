// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <cstring>
#include <functional>
struct C {
  int n = 0;
  int operator()(int x) {
    n += x;
    return n;
  }
};
template <class F> struct H {
  F f;
  void go(int x) { f(x); }
  void *raw() { return &f; }
};
void show(const char *s) { printf("%s\n", s); }
int main() {
  C c;
  H<std::reference_wrapper<C>> h{std::ref(c)};
  h.go(3);
  h.go(4);
  printf("%d\n", c.n);
  H<void (*)(const char *)> k{show};
  k.f("a");
  void *v = k.raw();
  printf("%d\n", v != nullptr);
  H<C> hc;
  static_cast<C *>(hc.raw())->n = 7;
  printf("%d\n", hc.f(1));
  size_t (*len)(const char *) = std::strlen;
  printf("%d\n", (int)len("four"));
  int (*cl)(FILE *) = fclose;
  printf("%d\n", cl(fopen("/dev/null", "r")));
  int (*pf)(const char *) = &puts;
  pf("x");
}
