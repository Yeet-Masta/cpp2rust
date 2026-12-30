// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <memory>
#include <string>
#include <utility>
struct Obs {
  virtual int on(int) = 0;
  virtual ~Obs() {}
};
struct P : Obs {
  int on(int x) override { return x + 1; }
};
template <class T> struct Q {
  T *p = nullptr;
  int n;
  Q() : n(1) {}
  explicit Q(T *q) : p(q), n(2) {}
  void swap(Q &o) {
    std::swap(p, o.p);
    std::swap(n, o.n);
  }
  void reset() { p = nullptr; }
};
int main() {
  P x;
  Q<Obs> a, b(&x);
  a.swap(b);
  printf("%d %d\n", a.p->on(3), b.p == nullptr);
  a.reset();
  printf("%d\n", !a.p);
}
