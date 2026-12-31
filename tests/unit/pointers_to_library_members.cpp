// ADDITIONAL_COMPILE_FLAGS: -std=c++17

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to member functions of library classes and to variadic functions.

#include <cstdarg>
#include <cstdio>
#include <functional>
#include <string>
#include <vector>
struct B {
  int a = 1;
  virtual int f(int x) { return x + a; }
  int g() const { return a * 2; }
};
struct D : B {
  int b = 2;
  int f(int x) override { return x - b; }
};
int sum(int n, ...) {
  va_list ap;
  va_start(ap, n);
  int s = 0;
  for (int i = 0; i < n; ++i)
    s += va_arg(ap, int);
  va_end(ap);
  return s;
}
int main() {
  int (B::*pf)(int) = &B::f;
  D d;
  B *b = &d;
  std::printf("%d %d\n", (b->*pf)(10), (d.*pf)(3));
  int (D::*pg)() const = &D::g;
  std::printf("%d\n", (d.*pg)());
  int B::*pm = &B::a;
  int D::*pd = pm;
  d.*pd = 9;
  std::printf("%d %d\n", d.a, (b->*pm));
  int (*ps)(int, ...) = sum;
  std::printf("%d\n", ps(3, 1, 2, 3));
  int (*pp)(const char *, ...) = std::printf;
  pp("%s\n", "hi");
  std::size_t (std::string::*sz)() const = &std::string::size;
  std::string s = "abc";
  std::printf("%zu\n", (s.*sz)());
  void (std::vector<int>::*pb)(const int &) = &std::vector<int>::push_back;
  std::vector<int> v;
  (v.*pb)(4);
  std::printf("%d\n", v[0]);
  auto mf = std::mem_fn(&std::string::length);
  std::printf("%zu\n", mf(s));
  std::printf("%d %d\n", pf == &B::f, pf != nullptr);
}
