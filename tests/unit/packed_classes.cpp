// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>
#pragma pack(push, 2)
struct Two {
  char a;
  int b;
  double c;
  short d;
};
#pragma pack(pop)
struct Inner {
  uint16_t x;
  uint32_t y;
};
struct __attribute__((packed)) Rec {
  uint8_t kind;
  Inner in;
  uint64_t id;
  float f[3];
  uint32_t flags : 5;
  uint32_t rest : 11;
  const char *name;
  Rec() : kind(1), in{2, 3}, id(4), f{1, 2, 3}, flags(6), rest(7), name("nm") {}
  uint64_t next() { return ++id; }
  float sum() const {
    float s = 0;
    for (int i = 0; i < 3; i++)
      s += f[i];
    return s;
  }
};
#pragma pack(push, 8)
struct Same {
  int a;
  char b;
};
#pragma pack(pop)
template <class T> T get(const unsigned char *p) {
  T t;
  std::memcpy(&t, p, sizeof t);
  return t;
}
int main() {
  std::printf("%zu %zu %zu %zu\n", sizeof(Two), sizeof(Rec), sizeof(Same),
              alignof(Rec));
  Two t{'a', 1, 2.5, 3};
  int old = t.b++;
  --t.b;
  t.b += 5;
  t.c *= 2;
  t.c++;
  int z = (t.b = 9);
  std::printf("%d %d %d %.1f %d\n", old, t.b, z, t.c, t.d);
  Rec r;
  r.in.y += 10;
  r.in.x++;
  r.id <<= 2;
  r.f[1] += 0.5f;
  r.f[2]++;
  r.flags += 30;
  r.rest--;
  std::printf("%u %u %llu %.1f %d %d %s\n", r.in.x, r.in.y,
              (unsigned long long)r.next(), r.sum(), r.flags, r.rest, r.name);
  unsigned char b[sizeof(Rec)];
  std::memcpy(b, &r, sizeof r);
  std::printf("%u %llu\n", get<uint32_t>(b + 5),
              (unsigned long long)get<uint64_t>(b + 9));
  Rec s = r;
  Inner in = s.in;
  in.y = 1;
  s.in = in;
  std::vector<Rec> v(2, s);
  v[1].id = 77;
  v[1].name++;
  std::printf("%u %u %llu %s\n", r.in.y, v[0].in.y, (unsigned long long)v[1].id,
              v[1].name);
  Rec *p = &v[0];
  p->id = p->in.y ? p->id + 1 : 0;
  uint8_t *raw = reinterpret_cast<uint8_t *>(&p->id);
  std::printf("%d\n", raw[0]);
  p->f[p->kind] = 8;
  std::printf("%.1f %d\n", p->f[1], p->id > 5 && p->f[1] < 9);
}
