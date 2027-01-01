// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// What is destroyed, and copied, when, and with which virtual methods.

#include <cstdio>
#include <cstdlib>
#include <exception>
struct A {};
struct B : virtual A {};
struct C : virtual A {};
struct D : virtual A {};
struct E : private B, public C, private D {};
void catches(E *e) {
  try {
    throw e;
  } catch (B *) {
    puts("B");
  } catch (A *p) {
    printf("A %d\n", p == e);
  }
  try {
    throw e;
  } catch (B *) {
    puts("B");
  } catch (D *) {
    puts("D");
  } catch (C *p) {
    printf("C %d\n", p == e);
  }
}
void g() noexcept {}
void f() {}
struct M {
  void m() noexcept {}
  void n() {}
};
void functions() {
  try {
    throw g;
  } catch (void (*)()) {
    puts("g");
  }
  try {
    throw g;
  } catch (void (*)() noexcept) {
    puts("gn");
  }
  try {
    throw f;
  } catch (void (*)() noexcept) {
    puts("fn");
  } catch (void (*)()) {
    puts("f");
  }
  try {
    throw &M::m;
  } catch (void (M::*)()) {
    puts("m");
  } catch (...) {
    puts("...");
  }
  try {
    throw &M::n;
  } catch (void (M::*)() noexcept) {
    puts("nn");
  } catch (void (M::*)()) {
    puts("n");
  }
}
// The vtable of the base while it is destroyed.
struct Base;
struct Member {
  Member(Base *b) : b(b) {}
  ~Member();
  Base *b;
};
struct Base {
  Base() : s(this) {}
  virtual void f() { puts("Base::f"); }
  Member s;
};
Member::~Member() { b->f(); }
struct Derived : Base {
  void f() override { puts("Derived::f"); }
};
int ad;
struct F1 {
  ~F1() { ++ad; }
};
struct F2 : F1 {
  ~F2();
};
F2::~F2() try { throw 1; } catch (...) {
  printf("ad %d\n", ad);
  return;
}
int j;
thread_local struct TL {
  int i;
  TL() : i(j) {}
} tl;
struct Copied {
  static Copied *s[5];
  Copied() { s[j++] = this; }
  Copied(const Copied &) { s[j++] = this; }
  ~Copied() {
    for (int k = 0; k < j; ++k)
      if (s[k] == this) {
        puts("known");
        return;
      }
    puts("unknown");
  }
};
Copied *Copied::s[5];
struct Holder {
  int i;
  Copied s;
};
struct Self {
  static Self *p;
  Self() { p = this; }
  Self(const Self &);
  ~Self() { puts(this == p ? "same" : "other"); }
};
Self *Self::p;
struct Agg {
  Self a;
};
struct Throws {
  Throws() {}
  Throws(const Throws &) { throw 1; }
};
int main() {
  E e;
  catches(&e);
  catches(nullptr);
  functions();
  {
    Derived d;
    d.f();
  }
  {
    F2 b;
  }
  j = 42;
  printf("%d\n", tl.i);
  j = 0;
  {
    Agg a = {Self()};
  }
  {
    Holder h;
    Holder h2 = h;
    printf("%d\n", j);
  }
  std::set_terminate([] {
    puts("terminate");
    exit(0);
  });
  try {
    throw Throws();
  } catch (Throws) {
  }
}
