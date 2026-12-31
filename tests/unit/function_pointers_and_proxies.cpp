// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to functions with reference parameters, and references to bits.

#include <algorithm>
#include <cstdio>
#include <functional>
#include <string>
#include <vector>
struct Base {
  virtual ~Base() = default;
  virtual int f(int) = 0;
};
struct D1 : Base {
  int f(int x) override { return x + 1; }
};
struct D2 : Base {
  int k;
  D2(int k) : k(k) {}
  int f(int x) override { return x * k; }
};
int apply(Base &b, int x) { return b.f(x); }
using Fn = int (*)(Base &, int);
int viaD(D1 &d, int x) { return d.f(x) + 100; }
int cb(const std::string &s) { return (int)s.size(); }
struct Reg {
  static std::vector<Fn> &all() {
    static std::vector<Fn> v;
    return v;
  }
  Reg(Fn f) { all().push_back(f); }
};
static Reg r1(apply);
static Reg r2(+[](Base &b, int x) { return b.f(x) - 1; });
void ref_out(int &a, const int &b) { a += b; }
typedef void (*VF)(int &, const int &);
int &pick(int &a, int &b) { return a > b ? a : b; }
struct W {
  int v;
};
int swaps = 0;
void swap(W &a, W &b) {
  ++swaps;
  int t = a.v;
  a.v = b.v;
  b.v = t;
}
int main() {
  std::vector<W> ws{{1}, {2}, {3}};
  std::reverse(ws.begin(), ws.end());
  std::iter_swap(ws.begin(), ws.begin() + 1);
  std::printf("%d %d %d\n", ws[0].v, ws[2].v, swaps);
  D2 d(3);
  for (auto f : Reg::all())
    std::printf("%d ", f(d, 5));
  auto g = reinterpret_cast<int (*)(Base &, int)>(viaD);
  std::printf("%d\n", g != nullptr);
  VF v = ref_out;
  int a = 1;
  v(a, 2);
  std::printf("%d\n", a);
  int b = 9;
  int &(*pk)(int &, int &) = pick;
  pk(a, b) = 0;
  std::printf("%d %d\n", a, b);
  int (*cc)(const std::string &) = cb;
  std::printf("%d\n", cc("abcd"));
  std::function<int(Base &, int)> ff = apply;
  D1 d1;
  std::printf("%d\n", ff(d1, 1));
  void *vp = reinterpret_cast<void *>(&cb);
  auto back = reinterpret_cast<int (*)(const std::string &)>(vp);
  std::printf("%d\n", back("xy"));
  std::vector<bool> vb{true, false, true};
  auto rf = vb[1];
  rf = true;
  std::vector<bool>::reference r2 = vb[0];
  r2.flip();
  bool t = vb[2];
  vb[2] = vb[0];
  std::iter_swap(vb.begin(), vb.begin() + 1);
  for (bool q : vb)
    std::printf("%d", q);
  std::printf(" %d\n", t);
  for (auto &&e : vb)
    e = !e;
  for (auto e : vb)
    std::printf("%d", (int)e);
  std::puts("");
  return 0;
}
