// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A reference to the element after the last one of an array, which is not read.

#include <cstdio>
struct V {
  int v[4] = {1, 2, 3, 4};
  int &operator[](unsigned i) { return v[i]; }
  const int &operator[](unsigned i) const { return v[i]; }
};
struct M {
  int m[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int (&row(unsigned i))[3] { return m[i]; }
  const int &at(unsigned i, unsigned j) const { return m[i][j]; }
};
int sum(const V &v) {
  int s = 0;
  unsigned i = 0;
  for (const int *p = &v[i]; i < 4; p = &v[++i])
    s += *p;
  return s;
}
int main() {
  V v;
  v[1] = 20;
  std::printf("%d %d\n", sum(v), (int)(&v[4] - &v[0]));
  int a[3] = {7, 8, 9};
  int *e = &a[3];
  int &first = a[0];
  int &last = a[3];
  first = 70;
  std::printf("%d %d\n", (int)(e - a), (int)(&last - &first));
  M m;
  m.row(1)[2] = 60;
  std::printf("%d %d %d\n", m.at(1, 2), m.at(0, 1),
              (int)(&m.at(1, 3) - &m.at(1, 0)));
}
