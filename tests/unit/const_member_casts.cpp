// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Casts that write members of a const object.

#include <cstdio>
template <class T> struct P {
  mutable T *v = nullptr;
  bool set(T *o, T *n) const {
    void **p = (void **)&v;
    if (*p != (void *)o)
      return false;
    *(void **)(&v) = (void *)n;
    return true;
  }
  T *get() const { return v; }
  void clear() const {
    *(const void **)&v = nullptr;
    *const_cast<T **>(&v) = nullptr;
    *reinterpret_cast<T **>(const_cast<T **>(&v)) = nullptr;
  }
};
struct Q {
  mutable int n = 1;
  int k = 2;
  void inc() const {
    *(unsigned *)&n += 2;
    *const_cast<int *>(&n) += 1;
    ++*(int *)&n;
    const_cast<int &>(k) = 9;
    *(char *)&n = 7;
  }
};
template <class T> struct R {
  T *v = nullptr;
  int k = 1;
  bool cas(const T *o, T *n) const {
    return o == v ? ((*(void **)&v) = (void *)n, true) : false;
  }
  void set(T *n) const {
    *(T **)&v = n;
    *(int *)&k = 5;
    *(unsigned *)&k += 1;
  }
};
int main() {
  R<int> rr;
  static int z = 3;
  std::printf("%d %d\n", rr.cas(nullptr, &z), *rr.v);
  rr.set(nullptr);
  std::printf("%d %d\n", rr.v == nullptr, rr.k);
  int a = 1, b = 2;
  const P<int> p;
  std::printf("%d\n", p.set(nullptr, &a));
  std::printf("%d %d\n", *p.get(), p.set(&b, &a));
  p.clear();
  std::printf("%d\n", p.get() == nullptr);
  Q q;
  const Q &r = q;
  r.inc();
  std::printf("%d %d\n", q.n, q.k);
}
