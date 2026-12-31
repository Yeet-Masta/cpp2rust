// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects in raw memory and in aligned storage.

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <memory>
#include <new>
#include <string>
#include <vector>
struct Dy {
  Dy *p;
  int k;
  Dy(Dy *p, int k) : p(p), k(k) {}
  ~Dy() { std::printf("~Dy%d\n", k); }
};
int get() { return 3; }
Dy dy(&dy, get());
struct Ag {
  std::string s;
  Ag *a;
};
Ag ag = {std::string("x") + "y", &ag};
struct alignas(32) Al {
  int v = 7;
};
struct SI {
  SI *me;
  int k;
};
SI si = {&si, 4};
SI arr[2] = {{&arr[1], 1}, {&arr[0], 2}};
struct Node {
  std::string n;
  Node *up;
};
Node root{"root", nullptr}, kid{"kid", &root};
void acc(int &a, int &b) {
  a = 1;
  b = 2;
  a += b;
  std::printf("%d %d\n", a, b);
}
void app(std::string &a, const std::string &b) {
  a += b;
  a += b;
}
struct P {
  std::vector<int> v;
  void add(const int &x) {
    v.push_back(x);
    v.push_back(x);
  }
};
int &pick(int &a, int &b, bool c) { return c ? a : b; }
int main() {
  std::printf("%d %s\n", dy.p->k, ag.a->s.c_str());
  Al *p = new Al;
  std::printf("%d %d\n", p->v, (int)(reinterpret_cast<std::uintptr_t>(p) % 32));
  delete p;
  int *q = new (std::nothrow) int(3);
  std::printf("%d\n", *q);
  delete q;
  std::printf("%d %d %d\n", si.me->me->k, arr[0].me->k, arr[1].me->k);
  std::printf("%s\n", kid.up->n.c_str());
  int z;
  acc(z, z);
  std::string s = "ab";
  app(s, s);
  std::printf("%s\n", s.c_str());
  P pp;
  pp.v = {5};
  pp.v.reserve(9);
  pp.add(pp.v[0]);
  std::printf("%zu %d\n", pp.v.size(), pp.v[2]);
  int a = 1, b = 2;
  pick(a, b, false) = 9;
  std::swap(pick(a, b, true), pick(a, b, false));
  std::printf("%d %d\n", a, b);
  void *raw = ::operator new(3 * sizeof(int[2]));
  auto *m = static_cast<int (*)[2]>(raw);
  m[1][1] = 6;
  m[2][0] = 5;
  std::printf("%d %d\n", m[1][1], *(m[1] + 2));
  ::operator delete(raw);
  alignas(16) char buf[64];
  auto *sp = new (buf) std::string("place");
  std::printf("%s\n", sp->c_str());
  std::destroy_at(sp);
  std::max_align_t mm{};
  (void)mm;
  std::printf("%zu\n", alignof(std::max_align_t));
  static const std::string &ls = std::string("ext");
  std::printf("%s\n", ls.c_str());
  return 0;
}
