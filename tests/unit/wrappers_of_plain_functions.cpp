// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A std::reference_wrapper of functions.

#include <algorithm>
#include <cstdio>
#include <functional>
#include <memory>
#include <string>
#include <utility>
#include <vector>

static int twice(int x) { return 2 * x; }
static int next(int x) noexcept { return x + 1; }
static void append(std::string &s, std::unique_ptr<int> p) {
  s += std::to_string(*p);
}
template <class F> static int apply(F f, int x) { return f(x); }
int main() {
  std::reference_wrapper<int(int)> f = twice;
  auto copy = f;
  printf("%d %d %d %d\n", f(4), std::ref(twice)(5), copy.get()(6),
         apply(std::ref(next), 7));
  copy = next;
  int (&plain)(int) = copy;
  printf("%d %d %d\n", copy(1), plain(2), &copy.get() == next);
  std::string text = "n";
  auto add = std::ref(append);
  add(text, std::make_unique<int>(3));
  printf("%s\n", text.c_str());
  std::vector<std::reference_wrapper<int(int)>> all{twice, next, f};
  int x = 1;
  for (auto &g : all) {
    x = g(x);
  }
  std::vector<int> v{1, 2, 3};
  std::transform(v.begin(), v.end(), v.begin(), std::ref(twice));
  std::function<int(int)> h = std::ref(next);
  printf("%d %d %d %d\n", x, v[2], h(8),
         std::bind(f, std::placeholders::_1)(9));
  printf("%d\n", std::invoke(f, 10) + std::__invoke(std::ref(twice), 1));
}
