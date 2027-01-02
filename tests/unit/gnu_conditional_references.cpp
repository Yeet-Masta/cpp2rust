// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References to the results of GNU conditional operators.

#include <cstdio>

struct S {
  S() : s(false) { ++c; }
  S(bool x) : s(x) { ++c; }
  ~S() { --c; }
  bool s;
  static int c;
};
int S::c = 0;
template <class T> using id = T;
static void f(int i) {
  const bool &&a = S(i == 1).s ?: S(true).s;
  printf("%d %d\n", a, S::c);
}
static void h(int i) {
  const bool &a = id<S[3]>{false, true, false}[i].s
                      ? id<S[2]>{true, false}[i].s
                      : id<S[4]>{true, false, true, false}[i].s;
  printf("%d %d\n", a, S::c);
}
int main() {
  f(0);
  printf("%d\n", S::c);
  h(0);
  h(1);
  printf("%d\n", S::c);
}
