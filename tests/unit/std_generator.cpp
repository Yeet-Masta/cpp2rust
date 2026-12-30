// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <cstdio>
#include <generator>
#include <ranges>
#include <stdexcept>
#include <string>
#include <vector>
std::generator<int> iota(int n) {
  for (int i = 0; i < n; ++i)
    co_yield i;
}
std::generator<std::string> strs() {
  std::string s = "l";
  co_yield s;
  co_yield s + "r";
  co_yield "lit";
  puts(s.c_str());
}
std::generator<const std::string &> refs(const std::vector<std::string> &v) {
  for (auto &s : v)
    co_yield s;
}
std::generator<int &> muts(std::vector<int> &v) {
  for (int &i : v)
    co_yield i;
}
struct Tree {
  int v;
  Tree *l, *r;
};
std::generator<int> walk(Tree *t) {
  if (t) {
    co_yield std::ranges::elements_of(walk(t->l));
    co_yield t->v;
    co_yield std::ranges::elements_of(walk(t->r));
  }
}
std::generator<const int &> crefs() { co_yield 5; }
std::generator<const int &> mixed() {
  std::vector<int> v{7, 8};
  co_yield std::ranges::elements_of(v);
  co_yield std::ranges::elements_of(crefs());
  co_yield 99;
}
std::generator<int> thrower() {
  co_yield 1;
  throw std::runtime_error("inner");
}
std::generator<int> outer() {
  try {
    co_yield std::ranges::elements_of(thrower());
  } catch (std::exception &e) {
    printf("[%s] ", e.what());
  }
  co_yield 2;
  throw std::runtime_error("outer");
}
struct Guard {
  ~Guard() { puts("guard"); }
};
std::generator<int> forever() {
  Guard g;
  for (int i = 0;; ++i)
    co_yield i;
}
int main() {
  for (int i : iota(4))
    printf("%d ", i);
  puts("");
  for (auto &&s : strs())
    printf("%s ", s.c_str());
  std::vector<std::string> v{"a", "bb"};
  for (const std::string &s : refs(v))
    printf("%s %d ", s.c_str(), &s == &v[0]);
  puts("");
  std::vector<int> m{1, 2, 3};
  for (int &i : muts(m))
    i *= 10;
  printf("%d %d\n", m[0], m[2]);
  Tree a{1, 0, 0}, c{3, 0, 0}, d{5, 0, 0}, b{2, &a, &c}, e{4, &b, &d};
  for (int i : walk(&e))
    printf("%d ", i);
  puts("");
  for (int i : mixed())
    printf("%d ", i);
  puts("");
  try {
    for (int i : outer())
      printf("%d ", i);
  } catch (std::exception &e) {
    puts(e.what());
  }
  for (int i : forever())
    if (i == 3)
      break;
  for (int i : forever() | std::views::filter([](int x) { return x % 2; }) |
                   std::views::take(3))
    printf("%d ", i);
  auto g = iota(3);
  auto it = g.begin();
  ++it;
  printf("%d\n", *it);
  it++;
  ++it;
  printf("%d\n", it == g.end());
}
