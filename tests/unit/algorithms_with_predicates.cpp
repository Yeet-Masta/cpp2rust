// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The overloads of the algorithms with a predicate.
#include <algorithm>
#include <execution>
#include <functional>
#include <initializer_list>
#include <iostream>
#include <iterator>
#include <vector>
int main() {
  std::vector<int> a{1, 2, 3, 4}, b{1, 2, 4, 4, 5}, o(8);
  auto p = std::mismatch(a.begin(), a.end(), b.begin(), b.end(),
                         std::equal_to<int>());
  std::cout << *p.first << *p.second << '\n';
  auto q = std::mismatch(std::execution::seq, a.begin(), a.end(), b.begin(),
                         b.end(), std::equal_to<int>());
  std::cout << *q.first << *q.second << '\n';
  auto e =
      std::set_intersection(std::execution::par, a.begin(), a.end(), b.begin(),
                            b.end(), o.begin(), std::less<int>());
  std::cout << e - o.begin() << o[0] << o[2] << '\n';
  auto m = std::minmax_element(std::execution::par, a.begin(), a.end(),
                               std::less<int>());
  std::cout << *m.first << *m.second << '\n';
  std::initializer_list<int> il{5, 6, 7};
  std::cout << *std::cbegin(il) << std::cend(il) - std::begin(il)
            << *std::rbegin(il) << std::size(il) << std::empty(il)
            << *std::data(il) << '\n';
  const auto &cil = il;
  std::cout << *std::cbegin(cil) << *std::crbegin(cil) << *(std::crend(cil) - 1)
            << '\n';
}
