// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arrays with many constant elements are data, not code.
#include <cstdint>
#include <cstdio>

#define X4(x) x, x + 1, x + 2, x + 3
#define X16(x) X4(x), X4(x + 50), X4(x * 3), X4(x ^ 5)
#define X64(x) X16(x), X16(x + 200), X16(x + 1000), X16(x * 7)
#define X256(x) X64(x), X64(x + 1), X64(x + 2), X64(x + 3)
#define X1024(x) X256(x), X256(x + 5), X256(x + 6), X256(x + 7)
#define X4096(x) X1024(x), X1024(x + 9), X1024(x * 2), X1024(x * 5)

enum Color : unsigned char { kRed, kBlue = 200 };
struct Mixed {
  int8_t a;
  double d;
  bool b;
  short s[8];
  float f;
  Color c;
};
#define M1(x) {x - 128, x * 0.1, x % 2 == 0, {X4(x), -x}, 1.0f / (x + 1), kBlue}
#define M8(x)                                                                  \
  M1(x), M1(x + 1), M1(x + 2), M1(x + 3), M1(x * 2), M1(x * 3), M1(x * 4),     \
      M1(x * 5)
#define M64(x)                                                                 \
  M8(x), M8(x + 1), M8(x + 2), M8(x + 3), M8(x + 4), M8(x + 5), M8(x + 6),     \
      M8(x + 7)

extern const uint32_t numbers[];
const uint32_t numbers[] = {X4096(1u)};
static uint16_t grid[64][64] = {
    {X64(1)}, {X64(2)}, {X64(3)}, {1, 2, 3}, {X64(1)}, {X64(2)},
    {X64(3)}, {X64(4)}, {X64(1)}, {X64(2)},  {X64(3)}, {X64(4)},
    {X64(1)}, {X64(2)}, {X64(3)}, {X64(4)},  {X64(1)}, {X64(2)},
    {X64(3)}, {X64(4)}, {X64(1)}, {X64(2)},  {X64(3)}, {X64(4)},
    {X64(1)}, {X64(2)}, {X64(3)}, {X64(4)},  {X64(1)}, {X64(2)},
    {X64(3)}, {X64(4)}, {X64(1)}, {X64(2)},  {X64(3)}, {X64(4)}};
static Mixed mixed[] = {M64(1), M64(2), M64(3), M64(4), M64(5), M64(6)};

static long next(int i) {
  static long big[] = {X4096(-3000000000L)};
  return ++big[i];
}

int main() {
  uint64_t hash = 7;
  for (uint32_t n : numbers)
    hash = hash * 31 + n;
  for (auto &row : grid)
    for (uint16_t n : row)
      hash = hash * 33 + n;
  double sum = 0;
  for (Mixed &m : mixed) {
    hash = hash * 31 + m.a + m.b + m.s[3] + m.s[4] + m.s[7] + m.c;
    sum += m.d + m.f;
    m.a = 1;
  }
  grid[3][4] = 9;
  const uint16_t *row = grid[3];
  std::printf("%llx %.10g %d %d\n", static_cast<unsigned long long>(hash), sum,
              row[4], mixed[5].a);
  std::printf("%ld %ld %ld\n", next(3), next(3), next(4000));
  std::printf("%zu %zu\n", sizeof numbers, sizeof mixed);
}
