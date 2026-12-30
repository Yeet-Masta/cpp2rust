// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdint>
#include <cstdio>
#include <cstring>
enum Color { RED, GREEN, BLUE };
enum class Kind : uint8_t { A, B, C };
struct Flags {
  bool on : 1;
  Color color : 3;
  Kind kind : 2;
  int s : 5;
  unsigned : 3;
  unsigned t : 9;
};
struct Header {
  uint8_t ihl : 4, version : 4;
  uint8_t tos;
  uint16_t len;
  uint32_t : 0;
  uint16_t off : 13, flags : 3;
};
struct Mixed {
  char c;
  unsigned a : 3;
  short s;
  long long big : 40;
  int : 0;
  int last : 7;
};
struct Pad {
  char c;
  int : 24;
  char d;
};
union View {
  struct {
    uint32_t lo : 12, mid : 8, hi : 12;
  } f;
  uint32_t raw;
};
class Reg {
  unsigned x : 4 = 3;
  unsigned y : 4;

public:
  Reg(unsigned v) : y(v) {}
  unsigned sum() const { return x + y; }
  void bump() {
    x++;
    this->y += x;
  }
  Reg &set(unsigned v) {
    x = v;
    return *this;
  }
  bool operator==(const Reg &) const = default;
};
struct Base {
  int b : 3;
  virtual int get() const { return b; }
  virtual ~Base() = default;
};
struct Der : Base {
  unsigned d : 6;
  int get() const override { return b + d; }
};
template <class T> void dump(const T &t) {
  unsigned char raw[sizeof(T)];
  std::memcpy(raw, &t, sizeof(T));
  for (unsigned char c : raw)
    std::printf("%02x", c);
  std::printf(" %zu\n", sizeof(T));
}
int take(int n) { return n * 2; }
int main() {
  Flags f{};
  f.on = true;
  f.color = BLUE;
  f.kind = Kind::C;
  f.s = -5;
  f.t = 300;
  dump(f);
  if (f.on && f.color == BLUE && f.kind == Kind::C)
    std::printf("%d %d\n", f.s, f.t);
  f.s--;
  f.t += 1000;
  f.on = !f.on;
  f.color = static_cast<Color>(f.color - 1);
  std::printf("%d %d %d %d\n", f.on, f.color, f.s, f.t);
  Header h{5, 4, 0, 1500, 185, 2};
  dump(h);
  h.len = h.ihl * 4;
  h.flags |= 1;
  std::printf("%d %d %d\n", h.len, h.flags, take(h.off));
  uint8_t wire[] = {0x45, 1, 2, 3, 4, 5, 6, 7};
  std::memcpy(&h, wire, sizeof h);
  std::printf("%d %d %d %d %d\n", h.ihl, h.version, h.len, h.off, h.flags);
  Header *p = &h;
  p->version = p->ihl = 9;
  std::printf("%d %d %d\n", p->version, p->ihl, ++p->version);
  Mixed m;
  std::memset(&m, 0, sizeof m);
  m.c = 1;
  m.a = 5;
  m.s = -2;
  m.big = -(1LL << 38);
  m.last = -64;
  dump(m);
  std::printf("%lld %d\n", (long long)m.big, m.last);
  Pad pad{1, 2};
  std::printf("%zu %d %d\n", sizeof pad, pad.c, pad.d);
  View v;
  v.raw = 0x12345678;
  std::printf("%x %x %x\n", v.f.lo, v.f.mid, v.f.hi);
  v.f.mid = 0xff;
  std::printf("%x\n", v.raw);
  Reg r(7);
  r.bump();
  r.set(12).bump();
  Reg r2 = r;
  std::printf("%u %d %zu\n", r.sum(), r == r2, sizeof r);
  Der d;
  d.b = 3;
  d.d = 60;
  Base &b = d;
  std::printf("%d\n", b.get());
  Flags arr[3] = {{true, RED, Kind::A, 1, 2}, {false, GREEN}};
  int total = 0;
  for (auto &x : arr) {
    x.t += 5;
    total += x.t + x.s;
  }
  auto [on, color, kind, s, t] = arr[0];
  std::printf("%d %d %d %d\n", total, on, s, t);
  const int &ref = f.s;
  std::printf("%d %d\n", ref, (f.s = 40, f.s));
}
