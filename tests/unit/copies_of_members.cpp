// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects that register their addresses, arrays and thrown temporaries.

#include <cstdio>
#include <cstdlib>
int j;
struct Copied {
  static Copied *s[9];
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
Copied *Copied::s[9];
struct Holder {
  int i;
  Copied s;
};
Holder t;
Holder f() { return t; }
void g(Copied) {}
int c;
struct A {
  int a;
  A(int n) : a(n) { ++c; }
  A(const A &o) : a(o.a) { ++c; }
  ~A() noexcept(false) {
    --c;
    if (a == 4)
      throw a;
  }
};
struct B {
  A a[2];
  ~B() {}
};
struct S {
  int id;
  static int next;
  S() : id(next++) { printf("S%d ", id); }
  S(const S &o) : id(next++) { printf("C%d<%d ", id, o.id); }
  ~S() { printf("~%d ", id); }
};
int S::next;
S make() { return S(); }
S pick(bool b) {
  S a;
  return b ? a : throw S();
}
int main() {
  g(f().s);
  printf("%d\n", j);
  try {
    B b = {3, 4};
  } catch (...) {
    puts("caught");
  }
  printf("c %d\n", c);
  try {
    S s0;
    throw s0;
  } catch (S s2) {
    puts("in");
  }
  puts("");
  try {
    pick(false);
  } catch (S &s) {
    printf("s%d\n", s.id);
  }
  puts("");
  try {
    throw S(make());
  } catch (const S &s) {
    printf("s%d\n", s.id);
  }
  puts("");
}
