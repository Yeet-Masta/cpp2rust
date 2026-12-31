// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arithmetic with the iterators of std::vector<bool>.

#include <cstddef>
#include <cstdio>
#include <deque>
#include <vector>
int main() {
  long l = 1;
  std::ptrdiff_t p = 2;
  std::vector<int> v{1, 2, 3, 4};
  std::printf("%d %d %d\n", *(v.begin() + l), *(v.begin() + p), v.begin()[l]);
  std::deque<int> d{1, 2, 3, 4};
  std::printf("%d %d %d\n", *(d.begin() + l), *(d.begin() + p), d.begin()[1]);
  std::vector<bool> b{true, false, true};
  auto i = b.begin();
  std::printf("%d %d\n", (int)*(i + l), (int)*(i + p));
  i += l;
  i -= 1;
  std::printf("%d %ld\n", (int)i[2], (long)(b.end() - i));
  const auto &c = b;
  auto j = c.begin();
  std::printf("%d %d\n", (int)*(1 + j), (int)j[l + 1]);
  return 0;
}
