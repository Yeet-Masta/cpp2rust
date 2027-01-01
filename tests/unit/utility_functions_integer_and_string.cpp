// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Comparisons of integers, pointer_traits, and conversions of numbers.
#include <cstdio>
#include <cstdlib>
#include <memory>
#include <string>
#include <utility>

static void integers() {
  printf("%d%d%d%d%d%d%d\n", std::cmp_less(-1, 1u), std::cmp_greater(-1, 1u),
         std::cmp_equal(1, 1u), std::cmp_not_equal(-1, 2u),
         std::cmp_less_equal(1, 1u), std::cmp_greater_equal(1, 1u),
         std::in_range<signed char>(300));
}

static void pointers() {
  std::pointer_traits<int *>::rebind<long> p = nullptr;
  int x = 3;
  printf("%d %d\n", *std::pointer_traits<int *>::pointer_to(x), p == nullptr);
  printf("%d\n", std::to_address(&x) == &x);
}

static void strings() {
  puts(std::to_string(3.5).c_str());
  puts(std::to_string(2.5f).c_str());
  puts(std::to_string(1.25L).c_str());
  puts(std::to_string(~0ull).c_str());
  std::wstring w = std::to_wstring(-4.5);
  printf("%ls\n", w.c_str());
  printf("%ls\n", std::to_wstring(7u).c_str());
  printf("%d %g %g %lu\n", std::stoi(L"12x"), std::stod(L"2.5"),
         (double)std::stold(L"3.5"), std::stoul(L"ff", nullptr, 16));
  size_t p;
  printf("%ld %zu\n", std::stol("77 a", &p), p);
}

int main() {
  integers();
  pointers();
  strings();
}
