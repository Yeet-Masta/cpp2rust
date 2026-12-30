// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <utility>
struct K {
  int *p;
  K() : p(new int(0)) {}
  explicit K(int v) : p(new int(v)) {}
  K(const K &o) : p(new int(*o.p)) {}
  K(K &&o) : p(o.p) { o.p = nullptr; }
  K &operator=(const K &o) {
    *p = *o.p;
    return *this;
  }
  ~K() { delete p; }
  bool operator<(const K &o) const { return *p < *o.p; }
};
int main() {
  std::map<K, int> m;
  K a(1);
  m[a] = 4;
  m[K(2)] = 5;
  std::pair<const K, int> q(a, 3);
  std::pair<K, int> r(a, 3);
  printf("%d %d %d %d\n", m[a], m[K(2)], *q.first.p, *r.first.p);
}
