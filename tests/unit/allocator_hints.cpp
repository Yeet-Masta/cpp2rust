// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Allocators with their own members for hints and pairs.
#include <cstdio>
#include <memory>
#include <string>
int main() {
  std::allocator<int> c;
  printf("%d\n", c.max_size() ==
                     std::allocator_traits<std::allocator<int>>::max_size(c));
  std::allocator<std::string> a;
  std::string *p = a.allocate(2);
  a.construct(p, "text");
  a.construct(p + 1, *p);
  printf("%s %s %d\n", p->c_str(), p[1].c_str(), a.address(*p) == p);
  a.destroy(p);
  a.destroy(p + 1);
  a.deallocate(p, 2);
  const int i = 4;
  std::allocator<int> b;
  printf("%d\n", b.address(i) == &i);
}
