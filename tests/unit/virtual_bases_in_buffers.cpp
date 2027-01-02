// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects with virtual bases in the memory of buffers.
#include <any>
#include <cstdio>
#include <memory>
#include <new>
#include <optional>
#include <variant>
#include <vector>
struct V {
  int v = 1;
  virtual ~V() {}
  virtual int id() { return 0; }
};
struct A : virtual V {
  int a = 2;
  int id() override { return 1; }
};
struct B : virtual V {
  int b = 3;
};
struct D : A, B {
  int d = 4;
  int id() override { return 2; }
};
struct Plain {
  int p = 7;
};
struct NV : virtual Plain {
  int n = 8;
};
struct Holds {
  char c = 'x';
  D d;
  NV nv[2];
  char e = 'y';
};
template <class T> struct Buf {
  alignas(T) unsigned char mem[sizeof(T)];
  int guard = 77;
  T *make() { return new (mem) T(); }
};
int main() {
  Buf<D> b;
  D *d = b.make();
  printf("%d %d %d %d %d %d\n", d->v, d->a, d->b, d->d, d->id(), b.guard);
  V *v = d;
  printf("%d\n", v->id());
  v->~V();
  Buf<Holds> h;
  Holds *p = h.make();
  printf("%c %d %d %d %c %d\n", p->c, p->d.v, p->nv[1].n, p->nv[1].p, p->e,
         h.guard);
  p->~Holds();
  std::optional<D> o(std::in_place);
  printf("%d\n", o->id());
  std::variant<int, NV> w = NV();
  printf("%d\n", std::get<1>(w).p);
  std::any x = D();
  printf("%d\n", std::any_cast<D &>(x).id());
  std::vector<D> many(3);
  many.push_back(D());
  printf("%d %d\n", many[3].v, many[2].id());
  D arr[3];
  printf("%d\n", (int)(sizeof(arr) / sizeof(arr[0])));
  void *raw = ::operator new(sizeof(NV));
  NV *nv = new (raw) NV;
  printf("%d\n", nv->p);
  nv->~NV();
  ::operator delete(raw);
}
