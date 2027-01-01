// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers that are forwarded to references to pointers to const.

#include <cstdio>
#include <utility>
struct F {
  int operator()(const int *const &p) const { return *p; }
  int operator()(const int *const &p, int k) const { return *p + k; }
};
template <class... Ts> int fwd(Ts &&...ds) {
  return F()(std::forward<Ts>(ds)...);
}
template <class T> int get(T *const &p) { return *p; }
template <class... Ts> int fwd2(Ts &&...ds) {
  return get<const int>(std::forward<Ts>(ds)...);
}
template <class T, class B> struct Off {
  int o;
  const T &operator()(const B *base) const { return base[o]; }
  template <class... Ts> const T &call(Ts &&...ds) const {
    return impl(std::forward<Ts>(ds)...);
  }
  const T &impl(const B *const &b) const { return b[o]; }
};
struct S {
  int v[3] = {4, 5, 6};
  const int &at(const Off<int, int> &o) const {
    const int *p = v;
    return o.call((const int *)v) < 0 ? *p : o.call(p);
  }
  int thru() const {
    const S *const &s = this;
    return fwd(&s->v[1]) + fwd(&s->v[2], 10);
  }
};
int main() {
  int a = 1;
  const int b = 2;
  const int *p = &b;
  int *q = &a;
  int *const r = &a;
  std::printf("%d %d %d %d\n", fwd(&a), fwd(p), fwd(q), fwd(r, 3));
  std::printf("%d %d %d\n", fwd2(&b), fwd2(p), fwd2(q));
  S s;
  std::printf("%d %d\n", s.at({2}), s.thru());
}
