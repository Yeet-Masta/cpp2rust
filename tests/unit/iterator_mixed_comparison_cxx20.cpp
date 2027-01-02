// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Comparisons of iterators and const iterators, which are rewritten.
#include <iostream>
#include <string>
#include <vector>
template <class C> void test(C c) {
  typename C::iterator i = c.begin() + 1;
  typename C::const_iterator j = c.cbegin() + 2;
  std::cout << (i == j) << (j == i) << (i != j) << (i < j) << (j < i) << (i > j)
            << (i <= j) << (j >= i) << (j - i) << (i - j) << '\n';
}
int main() {
  test(std::vector<int>{1, 2, 3});
  test(std::string("abc"));
  test(std::vector<std::string>{"a", "b", "c"});
}
