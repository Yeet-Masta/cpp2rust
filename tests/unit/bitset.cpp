// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <bitset>
#include <cstdio>
#include <iostream>
#include <string>
int main() {
  std::bitset<10> a, b(5), c("1100101"), d(std::string("0011"));
  std::bitset<70> big;
  big.set(69).set(3);
  a.set();
  a.reset(2);
  a.flip(0);
  a[5] = false;
  a[4] = a[2];
  a[1].flip();
  printf("%s %s %s\n", a.to_string().c_str(), b.to_string().c_str(),
         (b | c).to_string().c_str());
  printf("%zu %zu %d %d %d\n", a.count(), a.size(), a.any(), a.none(), a.all());
  printf("%lu %llu\n", c.to_ulong(), (c ^ b).to_ullong());
  printf("%s %s %s\n", (c << 2).to_string().c_str(),
         (c >> 2).to_string().c_str(), (~c).to_string().c_str());
  printf("%s %zu %d %d\n", (big >> 65).to_string().c_str(), big.count(),
         (bool)big[69], big.test(4));
  big <<= 1;
  big &= ~std::bitset<70>(16);
  printf("%zu %d\n", big.count(), big == std::bitset<70>());
  std::cout << b << ' ' << d << '\n';
  const auto k = c;
  printf("%d %d\n", (bool)k[0], k != c);
  constexpr std::bitset<8> ce(3);
  static_assert(ce[0], "");
  printf("%lu\n", ce.to_ulong());
}
