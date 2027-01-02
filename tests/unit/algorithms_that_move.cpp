// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Algorithms on elements that can only be moved.
#include <algorithm>
#include <cstdio>
#include <random>
#include <vector>
// algorithms on elements that only move
struct M {
  static int live;
  int v;
  explicit M(int v) : v(v) { ++live; }
  M(M &&o) : v(o.v) { ++live; }
  M &operator=(M &&o) {
    v = o.v;
    return *this;
  }
  ~M() { --live; }
  friend bool operator==(const M &a, const M &b) { return a.v == b.v; }
  friend bool operator<(const M &a, const M &b) { return a.v < b.v; }
};
int M::live;
int main() {
  std::vector<M> v;
  for (int i = 0; i < 50; ++i)
    v.emplace_back(i / 3);
  auto e = std::unique(v.begin(), v.end());
  printf("%d ", int(e - v.begin()));
  e = std::remove_if(v.begin(), e, [](const M &m) { return m.v % 2 == 0; });
  printf("%d ", int(e - v.begin()));
  e = std::remove(v.begin(), e, v[0]);
  printf("%d ", int(e - v.begin()));
  std::reverse(v.begin(), e);
  std::sort(v.begin(), e);
  std::rotate(v.begin(), v.begin() + 2, e);
  auto m = std::partition(v.begin(), e, [](const M &m) { return m.v > 7; });
  printf("%d ", int(m - v.begin()));
  std::stable_sort(v.begin(), e);
  std::stable_partition(v.begin(), e, [](const M &m) { return m.v % 3 == 0; });
  std::inplace_merge(v.begin(), v.begin(), e);
  std::make_heap(v.begin(), e);
  std::pop_heap(v.begin(), e);
  std::nth_element(v.begin(), v.begin() + 1, e);
  std::shuffle(v.begin(), e, std::minstd_rand(1));
  std::partial_sort(v.begin(), v.begin() + 2, e);
  printf("%d %d\n", v[0].v, M::live);
}
