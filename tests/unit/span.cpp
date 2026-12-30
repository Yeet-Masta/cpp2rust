// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <array>
#include <cstdio>
#include <iostream>
#include <span>
#include <string>
#include <vector>
int total(std::span<const int> s) {
  int t = 0;
  for (int x : s)
    t += x;
  return t;
}
void fill(std::span<int> s, int v) {
  for (auto &x : s)
    x = v++;
}
template <std::size_t N> int fixed(std::span<int, N> s) {
  return N * 100 + s[N - 1];
}
std::ostream &tab(std::ostream &o) { return o << "\t"; }
std::istream &skip(std::istream &i) {
  char c;
  i.get(c);
  return i;
}
int main() {
  int a[4] = {1, 2, 3, 4};
  std::vector<int> v{5, 6, 7};
  const std::vector<int> cv{1, 1};
  std::array<int, 3> r{7, 8, 9};
  printf("%d %d %d %d %d\n", total(a), total(v), total(cv), total(r),
         total({}));
  fill(v, 10);
  fill(std::span(a).subspan(1, 2), 50);
  fill(std::span<int>(r).last(1), 77);
  printf("%d %d %d %d %d %d\n", v[2], a[0], a[1], a[2], a[3], r[2]);
  std::span s(a);
  static_assert(decltype(s)::extent == 4);
  printf("%d %d\n", fixed(s), fixed(s.first<2>()));
  std::span<int> d = s;
  printf("%zu %zu %d %d %d\n", d.size(), d.size_bytes(), d.empty(), d.front(),
         d.back());
  std::sort(d.begin(), d.end(), [](int x, int y) { return x > y; });
  for (auto it = d.rbegin(); it != d.rend(); ++it)
    printf("%d ", *it);
  printf("%zu\n", std::as_bytes(d).size());
  std::string str = "abc";
  std::span<const char> cs(str);
  printf("%c%zu\n", cs[1], cs.size());
  std::span<int> e(v.begin(), v.end() - 1);
  d = e;
  printf("%d\n", total(d));
  std::cout << 1 << tab << 2 << std::endl;
}
