// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <memory>
#include <vector>
struct Z {
  int z = 9;
};
struct A : virtual Z {
  int a = 1;
};
struct B : virtual A, virtual Z {
  int b = 2;
  A &self() { return *this; }
};
struct C : A {
  int c = 3;
};
struct D : B {
  C m;
  int d = 4;
  int end = 77;
  D() {}
  D(int q) : D() { z = q; }
};
struct Io {
  virtual ~Io() {}
  int state = 0;
};
struct In : virtual Io {
  virtual int read() { return ++state; }
};
struct Out : virtual Io {
  virtual void write(int x) { state += x; }
};
struct InOut : In, Out {
  void write(int x) override { state += 2 * x; }
};
struct I1 {
  virtual int f() = 0;
};
struct I2 : virtual I1 {
  virtual int g() = 0;
};
struct Impl : virtual I1 {
  int f() override { return 42; }
};
struct Both : I2, Impl {
  int g() override { return f() + 1; }
};
int main() {
  D d;
  d.z = 5;
  d.m.z = 6;
  printf("%d %d %d %d %d %d %d\n", d.z, d.a, d.b, d.m.z, d.m.c, d.d, d.end);
  D e(8);
  printf("%d %d\n", e.z, e.self().z);
  D f = e;
  f.z++;
  printf("%d %d %d\n", e.z, f.z, f.m.z);
  Z *z = &e;
  A *a = &e;
  printf("%d %d\n", z->z, a == &e.self());
  D *n = nullptr;
  Z *nz = n;
  printf("%d\n", nz == nullptr);
  InOut io;
  In &i = io;
  Out &o = io;
  o.write(5);
  printf("%d\n", i.read());
  Io *p = &io;
  printf("%d %d\n", p->state, dynamic_cast<Out *>(p) == &o);
  Both b;
  I1 *i1 = &b;
  I2 *i2 = &b;
  printf("%d %d %d\n", i1->f(), i2->f(), i2->g());
  std::vector<D> v;
  for (int k = 0; k < 5; k++)
    v.push_back(D(k));
  for (auto &x : v)
    printf("%d%d ", x.z, x.end);
  printf("\n");
  std::vector<std::shared_ptr<Io>> q;
  q.push_back(std::make_shared<InOut>());
  q.push_back(std::make_shared<In>());
  for (auto &x : q)
    printf("%d ", dynamic_cast<Out *>(x.get()) != nullptr);
  printf("\n");
}
