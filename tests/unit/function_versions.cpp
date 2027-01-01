// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The versions of a function for the features of the processor.
#include <cstdio>
__attribute__((target("default"))) int f(int x) { return x + 1; }
__attribute__((target("avx2"))) int f(int x) { return x + 2; }
__attribute__((target_clones("avx2", "default"))) int g(int x) { return x * 3; }
extern "C" int lab(int) __asm__("real_lab");
int lab(int x) { return x - 1; }
int main() {
  int r = f(1);
  std::printf("%d %d %d\n", r == 2 || r == 3, g(2), lab(3));
  int (*p)(int) = f;
  std::printf("%d\n", p(1) == r);
}
