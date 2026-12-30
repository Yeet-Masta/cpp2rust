// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <cstdio>
#include <vector>
int main() {
  std::vector<int> v{5, 3, 1, 4};
  auto a = v.begin(), b = v.end();
  printf("%d %d\n", (a <=> b) < 0, (b <=> a) > 0);
}
