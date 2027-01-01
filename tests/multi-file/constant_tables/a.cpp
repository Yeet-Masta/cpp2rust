// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Another file has the arrays, of which one is constant data.
#include <cstdio>

extern const unsigned short large[];
extern const int small[];
extern int *const pointer;

int main() {
  unsigned hash = 1;
  for (int i = 0; i < 4096; ++i)
    hash = hash * 31 + large[i];
  std::printf("%u %d %d\n", hash, small[1], *pointer);
}
