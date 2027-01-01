// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Casts of null pointers, explicit objects and temporaries of new expressions.

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <new>
int count;
struct Tmp {
  int v;
  Tmp(int v) : v(v) { printf("tmp %d\n", v); }
  ~Tmp() { printf("~tmp %d\n", v); }
  int *addr() { return &v; }
};
struct Held {
  int v;
  Held(int *p) : v(*p) {}
  void *operator new(size_t n) {
    printf("new\n");
    return malloc(n);
  }
  void operator delete(void *p) {
    printf("delete\n");
    free(p);
  }
};
struct Plain {
  int v;
  Plain(int *p) : v(*p) {}
};
template <class T> void use(T *p) {
  printf("use %d\n", p->v);
  delete p;
}
struct Over {
  int v = 0;
  Over() {}
  Over(Over &o) : v(o.v + 1) {}
  Over(const Over &o) : v(o.v + 2) {}
  Over &operator=(Over &o) {
    v = o.v + 10;
    return *this;
  }
  Over &operator=(const Over &o) {
    v = o.v + 20;
    return *this;
  }
};
struct HasOver {
  Over o;
};
struct DerOver : Over {
  DerOver() {}
};
struct Explicit {
  int v = 3;
  operator int(this Explicit const &) { return 42; }
  int get(this Explicit const &self, int k) { return self.v * k; }
};
static int id(...) { return 1; }
struct Base {
  virtual ~Base() {}
  int x = 1;
};
struct Der : virtual Base {};
Base *base_ptr;
struct Pad {
  char c;
  int i;
  short s : 5;
};
static union {
  int gi;
  float gf;
};
unsigned hash(double d) {
  static union {
    unsigned asint[2];
    double asdouble;
  };
  asdouble = d;
  return asint[0] ^ asint[1];
}
struct Static {
  static int operator()(int x) { return x + 1; }
};
Static make_static() {
  printf("made\n");
  return {};
}
int main() {
  int arr[4] = {1, 2, 3, 4};
  auto n = std::uintptr_t(&arr[1]) - std::uintptr_t(&arr[0]);
  printf("%d\n", (int)n);
  gi = 7;
  printf("%d\n", gi);
  typedef int *IP;
  IP q = IP(std::uintptr_t(&arr[2]));
  printf("%d\n", *q);
  use(new Held(Tmp(1).addr()));
  use(new Plain(Tmp(2).addr()));
  const Over c;
  Over m, r1(c), r2(m);
  printf("%d %d\n", r1.v, r2.v);
  r1 = c;
  r2 = m;
  printf("%d %d\n", r1.v, r2.v);
  HasOver h1, h2(h1);
  const HasOver h3;
  h2 = h3;
  printf("%d\n", h2.o.v);
  h2 = h1;
  printf("%d\n", h2.o.v);
  DerOver d1, d2(d1);
  printf("%d ", d2.v);
  d2 = d1;
  printf("%d\n", d2.v);
  Explicit e;
  printf("%d %d\n", (int)e, e.get(2));
  printf("%d\n", id(nullptr, NULL));
  base_ptr = (Der *)0;
  printf("%d\n", base_ptr == nullptr);
  bool b(nullptr);
  printf("%d\n", b);
  int **pp = new int *(0);
  printf("%d\n", *pp == nullptr);
  delete pp;
  int *l = __builtin_launder(&arr[0]);
  printf("%d %d\n", *l, *__builtin_addressof(arr[1]));
  Pad p = {};
  p.c = 1;
  p.i = 2;
  p.s = 3;
  __builtin_clear_padding(&p);
  printf("%d %d %d\n", p.c, p.i, p.s);
  printf("%u\n", hash(3.1415));
  printf("%d\n", make_static()(4));
}
