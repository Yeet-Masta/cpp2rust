// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <cstdlib>
#include <new>
struct Alloc {
  void *(*take)(size_t);
  void (*give)(void *);
};
template <class T> struct S {
  static void *(*take)(size_t);
  static void (*give)(void *);
};
template <class T> void *(*S<T>::take)(size_t) = ::operator new;
template <class T> void (*S<T>::give)(void *) = ::operator delete;
static void *mine(size_t n) {
  std::printf("mine %zu\n", n);
  return std::malloc(n);
}
int main() {
  Alloc a = {operator new, operator delete };
  int *p = (int *)a.take(8);
  p[1] = 4;
  std::printf("%d\n", p[1]);
  a.give(p);
  int *q = (int *)S<int>::take(4);
  *q = 5;
  std::printf("%d\n", *q);
  S<int>::give(q);
  S<int>::take = mine;
  S<int>::give = std::free;
  q = (int *)S<int>::take(4);
  *q = 6;
  std::printf("%d\n", *q);
  S<int>::give(q);
  a.take = ::operator new[];
  a.give = ::operator delete[];
  a.give(a.take(3));
}
