// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Hashes of vectors, and comparisons of allocators and iterators.
#include <functional>
#include <iostream>
#include <map>
#include <memory>
#include <string>
#include <vector>

static void hashes() {
  std::vector<bool> b0, b1(100);
  std::hash<std::vector<bool>> h;
  h(b0);
  std::cout << (h(b0) == h(b0)) << (h(b1) == h(b0)) << '\n';
  std::hash<std::string> hs;
  hs("x");
  std::cout << (hs("x") == hs(std::string("x"))) << '\n';
}

static void allocators() {
  std::map<int, int> m;
  std::vector<int> v;
  std::cout << (m.get_allocator() == m.get_allocator())
            << (v.get_allocator() != v.get_allocator()) << '\n';
  std::allocator<int> a;
  std::allocator<char> b;
  std::cout << (a == b) << (a != b) << (a == a) << '\n';
}

int main() {
  hashes();
  allocators();
}
