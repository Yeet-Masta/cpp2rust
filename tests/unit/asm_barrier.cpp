// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Assembly without instructions is a barrier of the compiler.
#include <cstdio>

template <class T> static void escape(T &value) {
  asm volatile("" : "+m,r"(value) : : "memory");
}

int main() {
  int sum = 0;
  __asm__(".p2align 5");
  for (int i = 0; i < 4; ++i) {
    sum += i;
    escape(sum);
    if (sum > 2)
      __asm__ __volatile__("" ::: "memory");
  }
  std::printf("%d\n", sum);
  return 0;
}
