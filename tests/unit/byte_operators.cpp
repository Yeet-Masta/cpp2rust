// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <iostream>
#include <vector>
int main() {
  std::byte a{0x0F}, r[3]{};
  r[1] = std::byte{4};
  std::cout << std::to_integer<int>(a | std::byte{0xF0}) << ' '
            << std::to_integer<int>(r[1] | a) << ' '
            << std::to_integer<int>(~a & r[1]) << ' '
            << std::to_integer<unsigned>(~a ^ r[1]) << '\n';
  r[1] |= a;
  r[2] ^= r[1];
  (r[2] &= std::byte{6}) |= std::byte{0x40};
  std::vector<std::byte> v(3, std::byte{1});
  v[0] |= v[1] << 3;
  auto &x = v[2] ^= a;
  x = ~x;
  for (auto b : v)
    std::cout << std::to_integer<int>(b) << ' ';
  std::cout << std::to_integer<int>(r[1]) << ' ' << std::to_integer<int>(r[2])
            << '\n';
}
