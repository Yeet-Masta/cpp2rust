// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Names of types that have alignments of their own.

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <new>

typedef unsigned char N[8] __attribute__((aligned(8)));
typedef int I16 __attribute__((aligned(16)));
struct BN {
  N t;
};
struct C {
  char c;
  I16 i;
  char d;
};
struct D : BN {
  char e;
};
template <class T> int g() {
  typedef unsigned char type[sizeof(T)] __attribute__((aligned(8)));
  return __alignof(type);
}
template <class T> struct Opt {
  typedef unsigned char type[sizeof(T)] __attribute__((aligned(alignof(T))));
  bool has = false;
  type buf;
  T *p() { return reinterpret_cast<T *>(buf); }
  Opt(T v) : has(true) { new (buf) T(v); }
  ~Opt() { p()->~T(); }
};
int main() {
  printf("%d %zu %d\n", (int)__alignof(N), alignof(BN), g<int>());
  printf("%zu %zu %zu %zu %zu\n", sizeof(C), alignof(C), offsetof(C, i),
         offsetof(C, d), sizeof(D));
  C c{1, 2, 3};
  C cs[2] = {c, c};
  cs[1].i = 7;
  printf("%d %d\n", cs[0].i, cs[1].i);
  Opt<double> o(2.5);
  printf("%g %zu %zu %d\n", *o.p(), sizeof(o), alignof(Opt<double>),
         (int)(reinterpret_cast<uintptr_t>(o.p()) % alignof(double)));
}
