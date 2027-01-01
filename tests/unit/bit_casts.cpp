// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// std::bit_cast and __builtin_bit_cast between objects of the same size.
// { dg-do }
#include <array>
#include <bit>
#include <cstdint>
#include <cstdio>
struct P {
  short a, b;
};
struct F {
  unsigned x : 5, y : 27;
};
union U {
  int i;
  float f;
};
template <class T> T get(const P &p) { return std::bit_cast<T>(p); }
constexpr float half = std::bit_cast<float>(0x3f000000);
int main() {
  float f = 1.5f;
  std::printf("%x %g\n", std::bit_cast<unsigned>(f),
              std::bit_cast<double>(0x4000000000000000ull));
  P p = std::bit_cast<P>(0x00020001);
  std::printf("%d %d %d\n", p.a, p.b, get<int>(p));
  auto a = std::bit_cast<std::array<unsigned char, 4>>(f);
  std::printf("%d %d\n", a[3], a[2]);
  F b = __builtin_bit_cast(F, 33u);
  std::printf("%u %u %g\n", b.x, b.y, half);
  unsigned char c = 1;
  bool t = __builtin_bit_cast(bool, c);
  U u = __builtin_bit_cast(U, f);
  std::printf("%d %g\n", t, u.f);
  const char *s = "x";
  auto n = std::bit_cast<std::uintptr_t>(s);
  std::printf("%s\n", std::bit_cast<const char *>(n));
  P q = __builtin_bit_cast(P, p);
  std::printf("%d\n", q.b);
  return 0;
}
