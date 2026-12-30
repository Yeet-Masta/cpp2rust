// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdint>
#include <cstdio>
#include <memory>
#include <string>
#include <vector>
// Constructors that build in storage, defaults, and nested structs.
struct Item {
  std::string name;
  unsigned id : 10 = 700;
  bool live : 1 = true;
  int prio : 4;
  std::string note;
  Item(std::string n, int p) : name(std::move(n)), prio(p), note("n") {}
  Item() : prio(-1) {}
};
struct Agg {
  std::string s;
  unsigned a : 3;
  unsigned b : 13;
  std::string t;
};
struct Outer {
  int k;
  struct In {
    unsigned p : 4, q : 12;
  } in[2];
  In *next;
};
struct Only {
  int x;
  int : 8;
};
struct Lead {
  int : 4;
  unsigned v : 4;
};
struct Wide {
  uint64_t a : 64;
  uint64_t b : 33;
  uint64_t c : 31;
  bool z : 1;
};
template <int N> struct T {
  unsigned lo : N;
  unsigned hi : 32 - N;
};
struct Cmp {
  unsigned a : 2;
  int b : 6;
  auto operator<=>(const Cmp &) const = default;
};
int side = 0;
Item &pick(Item &i) {
  ++side;
  return i;
}
int main() {
  Item i("x", -3);
  Item j;
  printf("%s %u %d %d %s %d\n", i.name.c_str(), i.id, i.live, i.prio,
         i.note.c_str(), j.prio);
  pick(i).id += 400;
  pick(i).id = pick(i).id + 1;
  pick(i).live = side > 5;
  printf("%u %d %d\n", i.id, i.live, side);
  Agg a{"s", 9 & 7, 5000, "t"};
  Agg c = a;
  c.b++;
  auto p = std::make_unique<Agg>(c);
  p->a ^= 7;
  printf("%u %u %s %u %u\n", a.a, a.b, p->t.c_str(), p->a, p->b);
  Outer o{1, {{2, 3}, {4, 5}}, nullptr};
  o.next = &o.in[1];
  o.next->q *= 700;
  o.in[0].p = o.next->p-- + 20;
  printf("%d %d %d %zu\n", o.in[0].p, o.in[1].q, o.in[1].p, sizeof(Outer));
  printf("%zu %zu %zu %zu\n", sizeof(Only), sizeof(Lead), sizeof(Wide),
         sizeof(T<5>));
  Wide w{~0ull, 1ull << 32, 77, true};
  w.a >>= 1;
  w.b |= 5;
  w.c -= 78;
  printf("%llx %llx %llx %d\n", (unsigned long long)w.a,
         (unsigned long long)w.b, (unsigned long long)w.c, w.z);
  T<5> t{};
  t.lo = 33;
  t.hi = ~0u;
  printf("%u %u\n", t.lo, t.hi);
  Cmp x{1, -4}, y{1, 3};
  printf("%d %d\n", x < y, x == y);
  std::vector<Item> v;
  v.emplace_back("a", 1);
  v.push_back(j);
  for (auto &e : v)
    e.id /= 2;
  printf("%u %d\n", v[1].id, v[0].prio);
  auto f = [t]() mutable {
    t.lo++;
    return t.lo;
  };
  f();
  printf("%u\n", f());
  int n = w.z ? t.lo : t.hi;
  bool b = !w.z || t.lo;
  (void)(t.lo = 7, t.hi = 1);
  printf("%d %d %u\n", n, b, t.lo + t.hi);
  auto &[s, aa, bb, tt] = a;
  aa = 2;
  bb += 1;
  printf("%u %u\n", a.a, a.b);
  static Wide sw;
  static const Cmp k = {3, 4};
  sw.b = k.b;
  printf("%d\n", (int)sw.b);
}
