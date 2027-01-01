// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arrays at the end of an object, whose size is a macro.

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <new>
#define VAR 1
struct U16 {
  U16() {}
  unsigned char v[2];
  operator unsigned() const { return v[0] * 256 + v[1]; }
  unsigned twice() const { return 2 * (unsigned)*this; }
  U16 &operator=(unsigned i) {
    v[0] = i >> 8;
    v[1] = i;
    return *this;
  }
};
template <class T> struct Unsized {
  T arrayZ[VAR];
  const T &operator[](unsigned i) const { return arrayZ[i]; }
};
template <class T, class L> struct Arr {
  L len;
  T arrayZ[VAR];
};
struct Rule {
  U16 count;
  Unsized<U16> input;
};
template <class F> bool match(const Rule &r, F f) {
  const auto &input = r.input;
  return f(input.arrayZ[0]) && ((unsigned)r.count <= 1 || f(input.arrayZ[1])) &&
         input.arrayZ[2].twice() == 18;
}
int main() {
  void *m = std::malloc(64);
  Rule *r = new (m) Rule();
  r->count = 3;
  U16 *p = r->input.arrayZ;
  p[0] = 7;
  p[1] = 8;
  p[2] = 9;
  std::printf("%d %u %u\n", match(*r, [](unsigned v) { return v >= 7; }),
              (unsigned)r->input[2], (unsigned)r->input.arrayZ[1]);
  Arr<U16, U16> *a = new (m) Arr<U16, U16>();
  a->len = 2;
  (a->arrayZ + 1)[0] = 5;
  const auto &ca = *a;
  std::printf("%u %u\n", (unsigned)ca.arrayZ[1], ca.arrayZ[1].twice());
  Arr<int, int> *i = new (m) Arr<int, int>();
  i->arrayZ[1] = 4;
  i->arrayZ[2] = 6;
  i->arrayZ[1] += 2;
  std::printf("%d\n", i->arrayZ[1] + i->arrayZ[2]);
  std::free(m);
}
