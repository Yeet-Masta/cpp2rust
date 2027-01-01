// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Weak references, and symbol attributes of functions of C++.
#include <cstdio>
#include <cstdlib>
#include <string>
static int wr(int) __attribute__((weakref("absent")));
static size_t wl(const char *) __attribute__((weakref("strlen")));
extern "C" int real_target(int x) { return x + 100; }
static int wt(int) __attribute__((weakref("real_target")));
struct P {
  int a, b;
};
extern P nothing __attribute__((weak));
extern "C" int impl2(int a, double b) { return a + (int)b; }
extern "C" int pubx(int a, double b) __attribute__((alias("impl2")));
typedef int (*op)(int, int);
static int add(int a, int b) { return a + b; }
extern "C" {
op pick() { return add; }
}
int doit(int a, int b) __attribute__((ifunc("pick")));
int ver(const std::string &s, int n) __attribute__((target("default")));
int ver(const std::string &s, int n) __attribute__((target("sse4.2,popcnt")));
__attribute__((target("default"))) int ver(const std::string &s, int n) {
  return s.size() * n;
}
__attribute__((target("sse4.2,popcnt"))) int ver(const std::string &s, int n) {
  return __builtin_popcount(7) - 3 + s.size() * n;
}
static op table[] = {doit, add, nullptr};
int main() {
  if (wr)
    std::printf("?%d\n", wr(1));
  else
    std::puts("no wr");
  if (wl)
    std::printf("%zu\n", wl("four"));
  std::printf("%d\n", wt(1));
  std::printf("%d\n", &nothing ? nothing.a : -1);
  std::printf("%d %d %d\n", pubx(1, 2.5), doit(3, 4), table[0](5, 6));
  std::printf("%d\n", ver("abc", 4));
  int (*q)(const std::string &, int) = ver;
  std::printf("%d\n", q("ab", 2));
  std::printf("%d\n", __builtin_cpu_supports("sse2") != 0);
}
