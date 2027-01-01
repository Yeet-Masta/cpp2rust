// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers that leave the array in a struct for that in the next struct, and
// those to the row after the last one of a matrix.
#include <cstdio>
#include <cstring>
#include <vector>
struct V {
  float p[3];
  float n[3];
  unsigned short uv[2];
};
struct W {
  V v;
  int k[2];
};
static float sum(const float *pos, size_t count, size_t stride) {
  size_t s = stride / sizeof(float);
  float t = 0;
  for (size_t i = 0; i < count; ++i)
    t += pos[i * s] + pos[i * s + 1] * 2 + pos[i * s + 2] * 3;
  return t;
}
static void scale(float *pos, size_t count, size_t stride) {
  for (size_t i = 0; i < count; ++i) {
    float *p = pos + i * (stride / sizeof(float));
    p[0] *= 2;
    *(p + 1) += 1;
  }
}
static float total(const float points[][3], int count) {
  float t = 0;
  for (int i = 0; i < count; ++i) {
    const float *p = points[i];
    for (int axis = 0; axis < 3; ++axis)
      t += p[axis];
  }
  return t;
}
int main() {
  float corners[2][3][3] = {{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}},
                            {{1, 1, 1}, {2, 2, 2}, {3, 3, 3}}};
  std::printf("%g %g\n", total(corners[0], 6), total(corners[1], 3));
  std::vector<V> v;
  for (int i = 0; i < 5; ++i)
    v.push_back(V{{i * 1.f, i * 2.f, i * 3.f}, {0, 0, 1}, {1, 2}});
  std::printf("%g\n", sum(v[0].p, 5, sizeof(V)));
  scale(&v[0].p[0], 5, sizeof(V));
  std::printf("%g %g\n", sum(v[0].p, 5, sizeof(V)), v[4].p[1]);
  V a[3] = {v[1], v[2], v[3]};
  std::printf("%g\n", sum(a[0].p, 3, sizeof(V)));
  scale(a[0].p, 3, sizeof(V));
  std::printf("%g\n", a[2].p[0]);
  W w[2] = {{v[1], {1, 2}}, {v[2], {3, 4}}};
  std::printf("%g\n", sum(w[0].v.p, 2, sizeof(W)));
  scale(w[0].v.p, 2, sizeof(W));
  std::printf("%g\n", w[1].v.p[0]);
  int n = 3;
  unsigned buf[3][3] = {{1, 2, 3}, {4, 5, 6}, {7, 8, 9}};
  for (int i = 2; i >= 1; --i) {
    std::memmove(buf[i], buf[i + 1], (n - i - 1) * sizeof(buf[0]));
    --n;
  }
  unsigned *end = &buf[3][0];
  std::printf("%u %d\n", buf[1][0], end == buf[2] + 3);
}
