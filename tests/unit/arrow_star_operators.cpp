// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Overloads of ->*.
#include <cstdio>
#include <memory>
struct A {
  int v = 42;
  int get(int x) const { return v + x; }
};
struct Handle {
  A a;
  A *operator->() { return &a; }
  int &operator->*(int A::*p) { return a.*p; }
};
struct Flag {
  int bits;
  friend int operator->*(const Flag &f, int n) { return f.bits << n; }
};
int main() {
  Handle h;
  int A::*p = &A::v;
  h->*p = 7;
  printf("%d %d\n", h->*p, h->get(1));
  Flag f{3};
  printf("%d\n", f->*2);
  printf("%d\n", f.bits);
}
