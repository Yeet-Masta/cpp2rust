// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <utility>
template <class T> struct H {
  T *p;
  explicit H(T *p) : p(p) {}
  H(const H &) = delete;
  H(H &&o) noexcept : p(std::exchange(o.p, nullptr)) {}
  ~H() {
    if (p) {
      printf("~%d ", (int)*p);
      delete p;
    }
  }
  H &operator=(H o) noexcept {
    std::swap(p, o.p);
    return *this;
  }
};
struct C {
  int *p;
  C(int v) : p(new int(v)) {}
  C(const C &o) : p(new int(*o.p + 100)) {}
  ~C() {
    printf("~%d ", *p);
    delete p;
  }
  C &operator=(C o) {
    std::swap(p, o.p);
    return *this;
  }
};
struct Holder {
  H<long> h;
  C c;
};
H<long> make(long v) { return H<long>(new long(v)); }
int main() {
  H<int> a(new int(1)), b(new int(2));
  a = std::move(b);
  printf("%d %d\n", *a.p, b.p == nullptr);
  a = H<int>(new int(3));
  printf("%d\n", *a.p);
  Holder x{make(5), C(6)}, y{make(7), C(8)};
  x = std::move(y);
  printf("%ld %d %d\n", *x.h.p, *x.c.p, y.h.p == nullptr);
  C c(9), d(10);
  c = d;
  printf("%d\n", *c.p);
  c = std::move(d);
  printf("%d\n", *c.p);
  c = C(11);
  printf("%d\n", *c.p);
}
template <class T> struct Unused {
  T t;
  Unused(T t) : t(t) {}
  Unused(const Unused &) = delete;
  Unused(Unused &&) = default;
  Unused &operator=(Unused o) {
    std::swap(t, o.t);
    return *this;
  }
};
struct Un {
  Unused<int> a{3};
  int g() { return a.t; }
} un;
