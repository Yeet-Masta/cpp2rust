// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Chained calls of functions with explicit object parameters.
#include <cstdio>
struct Counter {
  int n = 0;
  Counter add(this auto self, int k) {
    self.n += k;
    printf("add %d\n", k);
    return self;
  }
};
struct Any {
  int v;
  template <class T> Any(T) : v(42) {}
};
int main() {
  printf("%d\n", Counter().add(1).add(2).add(3).n);
  auto l = [](this auto self, int k) {
    printf("l %d\n", k);
    return self;
  };
  l(1)(42)(100);
  auto g = [](this Any self) { return self.v; };
  printf("%d\n", g());
  auto fact = [](this auto &&self, int n) -> int {
    return n < 2 ? 1 : n * self(n - 1);
  };
  printf("%d\n", fact(5));
}
