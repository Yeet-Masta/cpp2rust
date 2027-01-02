// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::vector<bool>.
#include <cstdio>
#include <iterator>
#include <vector>
int main() {
  std::vector<bool> x{true, true};
  std::vector<bool>::reference r = x.emplace_back(false);
  printf("%d ", bool(r));
  r = true;
  printf("%d\n", bool(x[2]));
  auto i = x.emplace(x.begin(), false);
  printf("%d %zu\n", bool(*i), x.size());
  const std::vector<int> v{1, 2, 3};
  printf("%d\n", v.data() == &v.front());
  std::vector<int> w{1, 2, 3};
  std::vector<int>::reverse_iterator a = w.rbegin();
  std::vector<int>::const_reverse_iterator b = w.rend();
  printf("%d %d %d\n", int(b - a), int(a - b), a < b);
  std::vector<int>::iterator c = w.begin();
  std::vector<int>::const_iterator d = w.end();
  printf("%d %d\n", int(d - c), int(c - d));
}
