// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Classes with virtual bases and their own operator new.
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <new>
void *last;
struct Base {
  virtual ~Base() {}
  static void *operator new(size_t n) {
    last = ::operator new(n);
    return last;
  }
  static void operator delete(void *p) {
    printf("delete %d\n", p == last);
    ::operator delete(p);
  }
  static void check(const Base *b) {
    printf("same %d\n", dynamic_cast<const void *>(b) == last);
  }
};
struct L : virtual Base {
  double d = 1;
  ~L() { puts("~L"); }
};
struct R : virtual Base {
  double d = 2;
  ~R() { puts("~R"); }
};
struct Both : virtual L, virtual R {
  int x = 3;
  ~Both() { puts("~Both"); }
};
struct Abstract {
  virtual Abstract &operator=(const Abstract &) = 0;
  virtual int f() { return 1; }
};
struct Concrete : Abstract {
  int v = 4;
  using Abstract::operator=;
  Abstract &operator=(const Abstract &) override {
    puts("assign");
    return *this;
  }
  int f() override { return v; }
};
void vari(int n, ...) { printf("vari %d\n", n); }
int main() {
  Both *b = new Both;
  Base::check(b);
  L *l = b;
  Base::check(l);
  R *r = b;
  Base::check(r);
  printf("%g %g %d\n", l->d, r->d, b->x);
  delete r;
  alignas(16) char buf[sizeof(Both) + 16];
  memset(buf, 0x55, sizeof buf);
  Both *p = ::new (buf) Both();
  printf("%d\n", p->x);
  p->~Both();
  int same = 1;
  for (size_t i = sizeof(Both); i < sizeof buf; i++)
    same &= buf[i] == 0x55;
  printf("%d\n", same);
  Concrete c, d;
  d.v = 5;
  static_cast<Abstract &>(c) = d;
  printf("%d\n", c.f());
  int (Abstract::*pm)() = &Abstract::f;
  printf("%d\n", (c.*pm)());
}
