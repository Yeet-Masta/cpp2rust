// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <cstdio>
#include <vector>
template <class C> auto mk(C &c) {
  return [&](auto &&a, auto &&b) -> bool { return c(a, b); };
}
int main() {
  std::vector<int> v{5, 3, 1, 4};
  std::sort(v.begin(), v.end(), [](auto a, auto b) { return a > b; });
  printf("%d\n", v[0]);
  std::sort(v.begin(), v.end(), [](auto &&a, auto &&b) { return a < b; });
  printf("%d\n", v[0]);
  auto less = [](int a, int b) { return a > b; };
  std::sort(v.begin(), v.end(), mk(less));
  printf("%d\n", v[0]);
}
