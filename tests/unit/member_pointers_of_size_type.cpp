// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to functions whose types are written with size_t or without it.

#include <cstddef>
#include <cstdio>
struct S {
  size_t n() const { return 3; }
  size_t *p() { return nullptr; }
};
size_t f(size_t a) { return a; }
template <class R, class A> struct W {
  R (*p)(A);
  R go(A a) { return p(a); }
};
template <class R, class A> W<R, A> w(R (*p)(A)) { return {p}; }
template <class R, class C> R call(R (C::*m)() const, C &c) { return (c.*m)(); }
int main() {
  auto x = w(&f);
  std::printf("%zu\n", x.go(4));
  unsigned long (*q)(unsigned long) = f;
  std::printf("%lu\n", q(5));
  S s;
  std::printf("%zu\n", call(&S::n, s));
  unsigned long (S::*m)() const = &S::n;
  std::printf("%lu\n", (s.*m)());
}
