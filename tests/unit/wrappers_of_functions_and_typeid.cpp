// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A function made from another one, and operands of typeid that are evaluated.
#include <cstdio>
#include <functional>
#include <typeinfo>
#include <utility>
// a function wrapper made from another one with a convertible signature
template <int N, class T> struct Vec {
  T at[N];
  Vec() {}
  T &operator[](int i) { return at[i]; }
};
using Map = std::function<int(int)>;
template <class T> using Est = std::function<T(Map)>;
template <class T> using Est2 = std::function<T(Map)>;
template <class T> Est2<void> wrap(const Est<Vec<2, T>> est, Vec<2, T> &out) {
  return [est, &out](Map m) { out = est(m); };
}
struct Poly {
  virtual ~Poly() {}
};
struct PolyPtr {
  Poly *p;
  Poly &operator*() const { return *p; }
};
const std::type_info *last;
template <class T> bool evaluated() {
  bool r = false;
  const std::type_info &t = typeid((r = true), *(T *)0);
  last = &t;
  return r;
}
struct Plain {};
int main() {
  Vec<2, double> v;
  wrap<double>(
      [](Map m) {
        Vec<2, double> r;
        r[0] = m(1);
        r[1] = m(2);
        return r;
      },
      v)([](int x) { return x * 3; });
  printf("%g %g\n", v[0], v[1]);
  PolyPtr p{new Poly};
  const std::type_info *t = &typeid(*p);
  printf("%d\n", *t == typeid(Poly));
  delete p.p;
  printf("%d %d\n", evaluated<int>(), evaluated<Plain>());
  try {
    evaluated<Poly>();
    printf("no\n");
  } catch (std::bad_typeid &) {
    printf("bad typeid\n");
  }
}
