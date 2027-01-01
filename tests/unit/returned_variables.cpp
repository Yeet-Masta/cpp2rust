// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Returned variables aren't copied, and overriders return derived classes.
#include <cstdio>
#include <exception>
#include <new>
int copies;
struct X {
  int i;
  X() : i(0) {}
  X(const X &o) : i(o.i) { ++copies; }
  X(int n) : i(n) {}
  ~X() {}
};
X one() {
  X x(1);
  return x;
}
X two(bool b) {
  X x(2);
  if (b)
    return x;
  x.i = 3;
  return x;
}
template <class T> T three() {
  T t(4);
  t.i++;
  return t;
}
struct Agg {
  X a;
  X b;
};
Agg agg() {
  Agg r = {1, 2};
  return r;
}
struct Self {
  Self *self;
  Self() : self(this) {}
  Self(const Self &) : self(this) {}
  bool ok() const { return self == this; }
};
Self make() {
  Self s;
  return s;
}
struct Holder {
  Self s;
  int n;
};
Holder hold() { return {Self(), 1}; }
bool ok(const Holder &h) { return h.s.ok(); }
bool take(Holder h) { return h.s.ok(); }
constexpr int which(int n) {
  return __builtin_is_constant_evaluated() ? n : -n;
}
constexpr int g1 = which(1);
const int g2 = which(2);
int g3 = which(3);
struct Cov {
  virtual Cov *clone() const { return new Cov(*this); }
  virtual int id() const { return 1; }
  virtual ~Cov() {}
};
struct Other {
  virtual int o() const { return 9; }
  virtual ~Other() {}
};
struct Der : Other, Cov {
  Der *clone() const override { return new Der(*this); }
  int id() const override { return 2; }
};
struct VB {
  virtual VB *me() { return this; }
  virtual ~VB() {}
  int v = 5;
};
struct VD : virtual VB {
  VD *me() override { return this; }
  int d = 6;
};
struct VE : Other, VD {
  VE *me() override { return this; }
  int e = 7;
};
int main() {
  X a = one();
  std::printf("%d %d\n", a.i, copies);
  X b = two(true);
  X c = two(false);
  std::printf("%d %d %d\n", b.i, c.i, copies);
  X d = three<X>();
  std::printf("%d %d\n", d.i, copies);
  Agg e = agg();
  std::printf("%d %d %d\n", e.a.i, e.b.i, copies);
  Self s = make();
  std::printf("%d\n", s.ok());
  Holder h = hold();
  std::printf("%d %d %d\n", ok(h), ok(hold()), take(hold()));
  const int l1 = which(4);
  int l2 = which(5);
  static int l3 = which(6);
  int arr[which(3)];
  std::printf("%d %d %d %d %d %d %zu\n", g1, g2, g3, l1, l2, l3,
              sizeof arr / sizeof *arr);
  Der der;
  Cov *cov = &der;
  Cov *cl = cov->clone();
  std::printf("%d\n", cl->id());
  delete cl;
  VE ve;
  VB *vb = &ve;
  std::printf("%d %d\n", vb->me() == vb, vb->me()->v);
  VD *vd = &ve;
  std::printf("%d %d\n", vd->me() == vd, vd->me()->d);
  int n = -1;
  try {
    int *p = new int[n];
    delete[] p;
  } catch (std::bad_alloc &) {
    std::puts("bad");
  }
  return 0;
}
