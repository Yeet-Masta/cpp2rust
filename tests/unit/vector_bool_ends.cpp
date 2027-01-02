// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The first and the last elements of std::vector<bool>.
#include <cstdio>
#include <vector>
int main() {
  std::vector<bool> x(3);
  x.front() = true;
  x.back() = true;
  std::vector<bool>::reference r = x.back();
  auto q = x.front();
  q = false;
  const std::vector<bool> &c = x;
  printf("%d%d%d %d %d %d\n", int(x[0]), int(x[1]), int(x[2]),
         c.front() ? 1 : 0, c.back() ? 1 : 0, r ? 1 : 0);
  if (x.back())
    puts("yes");
  bool b = x.front();
  printf("%d\n", b || !x.back());
}
