// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <vector>
template <class T, int N> using Vec [[gnu::vector_size(N * sizeof(T))]] = T;
using V = Vec<int, 4>;
template <class T> T reduce(Vec<T, 4> v) {
  T r = 0;
  for (int i = 0; i < 4; ++i)
    r += v[i];
  return r;
}
struct Color {
  Vec<float, 4> c;
  Color operator*(float s) const { return {c * s}; }
};
int main() {
  V a{1, 2, 3, 4}, b{4, 3, 2, 1};
  V m = a > b ? a : b;
  std::cout << m[0] << m[1] << m[2] << m[3] << ' ' << reduce<int>(a) << '\n';
  V n = !(a - 1);
  std::cout << n[0] << n[1] << '\n';
  Color c{{1, 2, 3, 4}};
  c = c * 2;
  std::cout << c.c[3] << '\n';
  std::vector<V> list(3, a);
  list[1] += b;
  std::cout << list[1][0] << list[2][0] << ' ' << sizeof(V) << '\n';
  const V k = a;
  auto f = [k](int i) { return k[i]; };
  std::cout << f(2) << '\n';
}
