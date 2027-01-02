// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Lambdas as arguments of constructors, in functions with labels.

#include <cstdio>
#include <type_traits>
#include <utility>
template <class> struct fn;
template <class R, class... A> struct fn<R(A...)> {
  int tag = 0;
  fn() = default;
  template <class F,
            class = std::enable_if_t<!std::is_same_v<std::decay_t<F>, fn>>>
  fn(F &&f) : tag(f(1)) {}
  fn(const fn &o) : tag(o.tag) {}
  ~fn() {
    if (tag)
      printf("~%d\n", tag);
  }
};
int main() {
  int k = 5;
  fn<int(int)> f = [&k](int x) { return x + k; };
  fn<int(int)> g([&k](int x) { return x - k; });
  fn<int(int)> h = [](int x) { return x; }, i = +[](int x) { return x * 9; };
  printf("%d %d %d\n", f.tag, g.tag, h.tag);
  static int n;
  if (n++ > 2)
    return 0;
  goto l;
l:
  printf("l\n");
}
