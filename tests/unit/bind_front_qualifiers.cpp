// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The call operators of bound functions, and comparisons of void pointers.
#include <functional>
#include <iostream>
#include <memory>
#include <string>
#include <utility>
#include <vector>
struct F {
  int operator()() & { return 1; }
  int operator()() const & { return 2; }
  int operator()() && { return 3; }
  int operator()() const && { return 4; }
};
struct Node {
  int v;
  Node *next;
};
int main() {
  int a[3] = {1, 2, 3};
  void *v = a + 1;
  std::cout << (v == a + 1) << (&a[1] == v)
            << std::ranges::equal_to()(&a[0] + 1, v)
            << std::equal_to<>()(a + 2, v) << std::ranges::less()(a, v)
            << std::less<>()(v, a + 2)
            << std::ranges::greater_equal()(a + 1, (void *)(a + 1)) << '\n';
  const void *cv = &a[2];
  std::cout << (cv == v) << (cv > v) << std::less<const void *>()(v, cv)
            << '\n';
  std::pair<int, std::string> p(1, "a");
  std::cout << (&p.first == &std::get<0>(p)) << '\n';
  auto g = std::bind_front(F{});
  const auto cg = g;
  std::cout << g() << cg() << std::move(g)() << std::move(cg)() << '\n';
  std::vector<std::pair<Node *, int>> items;
  Node n1{1, nullptr}, n2{2, &n1};
  items.emplace_back(&n1, 1);
  items.emplace_back(&n2, 2);
  for (auto &[node, k] : items)
    std::cout << node->v << k << (node->next == nullptr);
  std::cout << '\n';
}
