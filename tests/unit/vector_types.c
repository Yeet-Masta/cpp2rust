// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=gnu17
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef int v4si __attribute__((vector_size(16)));
typedef unsigned v4su __attribute__((vector_size(16)));
typedef float v4sf __attribute__((vector_size(16)));
typedef double v2df __attribute__((vector_size(16)));
typedef unsigned char v16qu __attribute__((vector_size(16)));
typedef float f4 __attribute__((ext_vector_type(4)));
typedef float f3 __attribute__((ext_vector_type(3)));
typedef float f2 __attribute__((ext_vector_type(2)));
struct body {
  v4sf at, speed;
  char tag;
};
static v4sf advance(struct body *b, float dt) {
  b->at += b->speed * dt;
  return b->at;
}
static float dot(v4sf a, v4sf b) {
  v4sf p = a * b;
  return p[0] + p[1] + p[2] + p[3];
}
static void show(v4si v) {
  for (int i = 0; i < 4; ++i)
    printf("%d ", v[i]);
  puts("");
}
static float sum(const float *p, int n) {
  v4sf s = {0};
  int i = 0;
  for (; i + 4 <= n; i += 4) {
    v4sf x;
    memcpy(&x, p + i, sizeof x);
    s += x;
  }
  float r = s[0] + s[1] + s[2] + s[3];
  for (; i < n; ++i)
    r += p[i];
  return r;
}
int main(void) {
  v4si a = {1, -2, 3, 4}, b = a * 2 + 1;
  show(b);
  show(a > 2);
  show(a == b);
  show(-a);
  show(~a);
  show(a << 2);
  show(a >> 1);
  show(a % 2);
  show(a & 3 | 8);
  show(b - a / 2);
  a[1] = 40;
  a[2]++;
  a += b;
  a <<= 1;
  show(a);
  v4su u = {0xffffffffu, 2, 3, 4};
  u += 1;
  printf("%u %u\n", u[0], u[3]);
  v4sf f = {1.5f, 2, 3, 4};
  printf("%g %g\n", dot(f, f), f[2]);
  struct body body = {{0, 0, 0, 1}, {1, 2, 3, 0}, 't'};
  advance(&body, 0.5f);
  v4sf at = advance(&body, 0.5f);
  printf("%g %g %g %zu %zu\n", at[0], at[1], body.at[2], sizeof body,
         _Alignof(v4sf));
  float data[7] = {1, 2, 3, 4, 5, 6, 7};
  printf("%g\n", sum(data, 7));
  v4si bits = (v4si)f;
  printf("%#x\n", bits[0]);
  uint64_t two =
      (uint64_t)(__typeof__(int __attribute__((vector_size(8))))){1, 2};
  printf("%#llx\n", (unsigned long long)two);
  v4si shuffled = __builtin_shufflevector(a, b, 3, 2, 5, 4);
  show(shuffled);
  show(__builtin_convertvector(f, v4si));
  v16qu bytes = {0};
  for (int i = 0; i < 16; ++i)
    bytes[i] = i * 20;
  bytes += 10;
  printf("%d %d\n", bytes[15], bytes[2]);
  f4 p = {1, 2, 3, 4};
  p.x = 10;
  p.zw = p.yx;
  printf("%g %g %g %g\n", p.x, p.y, p.z, p.w);
  f3 q = p.zyx;
  printf("%g %g %g %zu\n", q.x, q.y, q.z, sizeof q);
  f2 h = p.hi;
  f4 joined = (f4){h.x, h.y, 5, 6};
  printf("%g %g %g\n", h.x, joined.y, joined.s3);
  v4sf grid[2] = {{1, 2, 3, 4}, {5, 6, 7, 8}};
  v4sf *g = grid;
  g[1][2] = 70;
  printf("%g %g\n", (*(g + 1))[2], ((float *)grid)[5]);
  float *lane = (float *)&grid[0] + 1;
  *lane = 20;
  printf("%g\n", grid[0][1]);
  v4sf z = {};
  printf("%g\n", z[3]);
  v2df d = {1, 2};
  d /= 4;
  printf("%g %g\n", d[0], d[1]);
  return 0;
}
