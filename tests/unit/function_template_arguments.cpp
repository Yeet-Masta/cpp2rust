// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions as template arguments, and objects that convert to functions.
#include <cstdio>
void over(int x) { printf("int %d\n", x); }
void over(double x) { printf("double %g\n", x); }
template <void (*F)(int)> void call() {
  (*F)(3);
  F(4);
  (**F)(5);
}
template <void (&F)(double)> void call_ref() { F(1.5); }
typedef int (*Fn)(int);
int twice(int x) { return 2 * x; }
struct Converts {
  Fn f;
  operator Fn() const { return f; }
};
typedef int (&Ref)(int);
struct ConvertsRef {
  operator Ref() const { return twice; }
};
struct ConvertsConst {
  const Fn f;
  operator const Fn &() const { return f; }
};
template <class T> const char *name() { return "other"; }
template <> const char *name<char>() { return "char"; }
template <class T> class Friendly {
  friend const char *name<char>();
  int secret = 9;

public:
  const char *get() { return name<char>(); }
  const char *get_int() { return name<int>(); }
};
int main() {
  call<&over>();
  call<over>();
  call_ref<over>();
  Converts c{twice};
  printf("%d\n", c(4));
  printf("%d\n", ConvertsRef()(5));
  ConvertsConst k{twice};
  printf("%d\n", k(6));
  auto lambda = [](int x) { return x + 1; };
  printf("%d\n", (+lambda)(1));
  Friendly<int> f;
  printf("%s %s\n", f.get(), f.get_int());
}
