// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdint>
#include <cstdio>
#include <map>
enum class Flags : uint8_t { None = 0, A = 1, B = 2, C = 4 };
constexpr Flags operator|(Flags a, Flags b) {
  return static_cast<Flags>(static_cast<uint8_t>(a) | static_cast<uint8_t>(b));
}
constexpr Flags operator&(Flags a, Flags b) {
  return static_cast<Flags>(static_cast<uint8_t>(a) & static_cast<uint8_t>(b));
}
Flags &operator|=(Flags &a, Flags b) { return a = a | b; }
enum Tag { T1 = 1, T2, T3 = 8 };
enum class Op : unsigned { Push = 1, Pop = 0xffffffffu };
enum class Empty : int {};
struct S {
  Flags f = Flags::A | Flags::C;
  Tag t;
  Op ops[2];
};
const char *name(Tag t) {
  switch (t) {
  case T1:
    return "T1";
  case T2:
    return "T2";
  default:
    return "?";
  }
}
constexpr Flags kAll = Flags::A | Flags::B | Flags::C;
int main(int argc, char **argv) {
  Flags f = Flags::A;
  f |= Flags::C;
  printf("%d %d\n", static_cast<int>(f), (f & Flags::B) == Flags::None);
  S s{};
  s.t = static_cast<Tag>(argc + 5);
  printf("%d %s %s\n", s.t, name(s.t), name(T2));
  printf("%u\n", static_cast<unsigned>(static_cast<Op>(77 + argc)));
  Empty e = static_cast<Empty>(argc * 3), z{};
  printf("%d %d %d\n", static_cast<int>(e), e == z, e > z);
  std::map<Flags, int> m;
  m[f] = 3;
  m[kAll] = 4;
  for (auto &[k, v] : m)
    printf("%d=%d ", int(k), v);
  switch (f) {
  case Flags::A:
    printf("A\n");
    break;
  case kAll:
    printf("all\n");
    break;
  default:
    printf("other %d\n", int(f));
  }
  s.f = f;
  printf("%d %zu\n", int(s.f), sizeof(Flags));
  Tag bits = Tag(T1 | T3);
  printf("%d\n", bits + 1);
}
