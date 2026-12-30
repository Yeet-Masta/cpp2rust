// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <string>
#include <vector>
template <size_t N> char last(std::string &s) {
  for (size_t i = 0; i < 1; ++i)
    s[N - 1 - i] = 'x';
  return s[N - 1];
}
int main() {
  std::string s = "abc";
  std::vector<int> v{1, 2};
  unsigned long i = 1;
  unsigned long long j = 0;
  v[i] = 5;
  v[j + 1] += 1;
  s[i + 1] = 'd';
  return v[i] - 6 + (last<3>(s) != 'x') + (s[2ul - i] != 'b');
}
#include <cstdio>
struct A {
  std::vector<int> v{3, 4};
  std::string s = "xy";
  int f(unsigned long i) {
    v.resize(i + 2);
    return v[i] + v.at(i) + s[i] + __builtin_popcountll(i) + __builtin_ctz(8) +
           __builtin_ffs(0) + __builtin_parity(7);
  }
} a;
struct P {
  P() { printf("%d\n", a.f(1)); }
} p;
