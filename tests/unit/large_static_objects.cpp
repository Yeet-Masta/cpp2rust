// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static objects of classes that are larger than the stack.

#include <array>
#include <cstdio>
#include <memory>
#include <set>
#include <string>
#include <vector>
struct Seg {
  long long t[1 << 18];
  int lazy[1 << 18];
  int n = 5;
  Seg() { t[7] = 3; }
  void up(int i, long long v) { t[i] += v; }
  ~Seg() { printf("~Seg %lld\n", t[7]); }
};
static Seg seg;
static Seg two[2];
struct Poly {
  virtual ~Poly() {}
  char pad[1 << 20];
  int k = 4;
  virtual int f() { return k; }
};
static Poly poly;
struct Item {
  std::string s = "x";
  int w[20];
};
static Item items[20000];
extern std::set<int> sets[60000];
std::set<int> sets[60000];
static float mat[1024][512];
static const int prim[300000] = {2, 3, 5};
static std::array<std::array<int, 1000>, 600> aa;
static std::array<std::string, 50000> strs;
static int *ptrs[200000] = {&seg.n};
static int (*fns[200000])(const char *, ...);
static std::vector<int> vs[50000] = {{1, 2}, {3}};
thread_local int tl[300000];
static Seg *heap() {
  static Seg s;
  s.up(7, 1);
  return &s;
}
int main() {
  seg.up(7, 2);
  two[1].up(7, 5);
  printf("%lld %d %d %lld\n", seg.t[7], seg.n, poly.f(), two[1].t[7]);
  printf("%s %zu %zu\n", items[19999].s.c_str(), sets[59999].size(),
         sets[1].insert(3).second + sets[1].size());
  mat[1023][511] = 2.5;
  printf("%g %d %d\n", mat[1023][511], prim[2], prim[299999]);
  aa[599][999] = 8;
  strs[49999] += "ab";
  printf("%d %s %d %d\n", aa[599][999], strs[49999].c_str(), *ptrs[0],
         ptrs[199999] == nullptr && fns[5] == nullptr);
  printf("%zu %zu %zu\n", vs[0].size(), vs[1].size(), vs[49999].size());
  tl[299999] = 3;
  printf("%d %lld\n", tl[299999], (heap(), heap())->t[7]);
  auto *p = new Seg;
  p->up(7, 9);
  printf("%lld\n", p->t[7]);
  delete p;
  auto u = std::make_unique<Seg>();
  printf("%d\n", u->n);
  auto sh = std::make_shared<Seg>();
  printf("%d\n", sh->n);
}
