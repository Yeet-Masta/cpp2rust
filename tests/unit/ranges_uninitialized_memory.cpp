// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The algorithms for raw memory in std::ranges.

#include <algorithm>
#include <cstdio>
#include <memory>
#include <new>
#include <ranges>
#include <string>
#include <vector>
struct N {
  std::string s;
  N(const char *c) : s(c) {}
  N() : s("d") {}
};
struct Agg {
  int a;
  std::string b = "dflt";
  int c = a + 1;
};
int main() {
  alignas(std::string) unsigned char raw[4 * sizeof(std::string)];
  auto *p = reinterpret_cast<std::string *>(raw);
  std::vector<std::string> v{"a", "bb", "ccc"};
  auto r = std::ranges::uninitialized_copy(v.begin(), v.end(), p, p + 4);
  std::printf("%td\n", r.out - p);
  std::ranges::construct_at(p + 3, 3, 'z');
  for (int i = 0; i < 4; ++i)
    std::printf("%s ", p[i].c_str());
  std::ranges::destroy(p, p + 4);
  std::ranges::uninitialized_fill_n(p, 2, "ff");
  std::printf("%s\n", p[1].c_str());
  std::ranges::destroy_n(p, 2);
  std::ranges::uninitialized_default_construct(p, p + 2);
  std::printf("[%s]\n", p[0].c_str());
  std::ranges::destroy_at(p);
  std::ranges::destroy_at(p + 1);
  Agg x{.a = 4};
  Agg y{1, "q"};
  std::printf("%d %s %d %s %d\n", x.c, x.b.c_str(), y.a, y.b.c_str(), y.c);
  auto q = std::make_unique<Agg>(Agg{2});
  std::printf("%d\n", q->c);
  return 0;
}
