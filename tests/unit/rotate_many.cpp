// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Rotations and stable partitions of long ranges.
#include <algorithm>
#include <cstdio>
#include <forward_list>
#include <list>
#include <numeric>
#include <vector>
int main() {
  std::vector<int> v(100000);
  std::iota(v.begin(), v.end(), 0);
  auto it = std::rotate(v.begin(), v.begin() + 1, v.end());
  printf("%d %d %d\n", (int)(it - v.begin()), v[0], v.back());
  it = std::rotate(v.begin(), v.end() - 3, v.end());
  printf("%d %d %d\n", (int)(it - v.begin()), v[0], v.back());
  it = std::stable_partition(v.begin(), v.end(),
                             [](int x) { return x % 3 == 0; });
  printf("%d %d %d\n", (int)(it - v.begin()), v[1], v.back());
  for (int k = 0; k <= 7; ++k) {
    std::forward_list<int> f{1, 2, 3, 4, 5, 6, 7};
    auto m = std::rotate(f.begin(), std::next(f.begin(), k), f.end());
    for (int x : f)
      printf("%d", x);
    printf(" %d\n", (int)std::distance(f.begin(), m));
  }
  std::list<int> l{5, 1, 4, 2, 3, 6};
  int calls = 0;
  auto p = std::stable_partition(l.begin(), l.end(), [&](int x) {
    ++calls;
    return x % 2 == 0;
  });
  for (int x : l)
    printf("%d", x);
  printf(" %d %d\n", *p, calls);
  std::vector<int> w(20000);
  for (int i = 0; i < 10000; ++i) {
    w[i] = 2 * i;
    w[i + 10000] = 2 * i + 1;
  }
  std::inplace_merge(w.begin(), w.begin() + 10000, w.end());
  printf("%d\n", std::is_sorted(w.begin(), w.end()));
}
