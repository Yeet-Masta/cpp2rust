// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <ranges>
#include <string>
#include <vector>

std::vector<int> a{1, 2, 3, 4, 5};
std::vector<char> b{'a', 'b', 'c'};

void test_zip() {
  for (auto [x, y] : std::views::zip(a, b))
    std::cout << x << y;
  std::cout << "\n";
}

void test_enumerate() {
  for (auto [i, x] : std::views::enumerate(a))
    std::cout << i << x;
  std::cout << "\n";
}

void test_chunk() {
  for (auto c : a | std::views::chunk(2)) {
    for (int x : c)
      std::cout << x;
    std::cout << "|";
  }
  std::cout << "\n";
}

void test_slide() {
  for (auto c : a | std::views::slide(3)) {
    for (int x : c)
      std::cout << x;
    std::cout << "|";
  }
  std::cout << "\n";
}

void test_adjacent() {
  for (auto [x, y] : a | std::views::adjacent<2>)
    std::cout << x * y;
  std::cout << "\n";
}

void test_stride() {
  for (int x : a | std::views::stride(2))
    std::cout << x;
  std::cout << "\n";
}

void test_cartesian_product() {
  for (auto [x, y] : std::views::cartesian_product(a, b))
    std::cout << x << y;
  std::cout << "\n";
}

void test_chunk_by() {
  for (auto g :
       a | std::views::chunk_by([](int x, int y) { return y % 3 != 0; })) {
    for (int x : g)
      std::cout << x;
    std::cout << "|";
  }
  std::cout << "\n";
}

void test_zip_transform_and_repeat() {
  for (int x :
       std::views::zip_transform([](int x, char c) { return x + c; }, a, b))
    std::cout << x;
  for (int x : std::views::repeat(7, 2))
    std::cout << x;
  std::cout << "\n";
}

void test_as_rvalue_and_as_const() {
  for (int x : a | std::views::adjacent_transform<2>(
                       [](int x, int y) { return x * y; }))
    std::cout << x;
  for (auto &&x : a | std::views::as_rvalue)
    std::cout << x;
  for (auto &x : a | std::views::as_const)
    std::cout << x;
  std::cout << "\n";
}

int main() {
  test_zip();
  test_enumerate();
  test_chunk();
  test_slide();
  test_adjacent();
  test_stride();
  test_cartesian_product();
  test_chunk_by();
  test_zip_transform_and_repeat();
  test_as_rvalue_and_as_const();
}
