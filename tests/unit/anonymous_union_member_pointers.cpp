// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to the members of an anonymous union.

#include <cstdio>
#include <string>
struct V {
  int k;
  union {
    int i;
    float f;
    struct {
      short lo, hi;
    } s;
  };
  std::string name;
};
struct D : V {
  int z;
};
int main() {
  V v[2];
  v[1].k = 7;
  v[1].name = "nm";
  v[1].i = 0x10002;
  int V::*p = &V::i;
  float V::*q = &V::f;
  std::printf("%d\n", v[1].*p);
  v[1].*q = 1.5f;
  std::printf("%g %d %s\n", v[1].f, v[1].k, v[1].name.c_str());
  D d;
  d.i = 5;
  int D::*r = p;
  std::printf("%d\n", d.*r);
  V *vp = v + 1;
  vp->*p = 9;
  std::printf("%d %s\n", v[1].i, v[1].name.c_str());
  std::string V::*n = &V::name;
  (vp->*n) += "x";
  std::printf("%s\n", v[1].name.c_str());
  return 0;
}
