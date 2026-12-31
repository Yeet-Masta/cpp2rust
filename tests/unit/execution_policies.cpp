// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <execution>
#include <iostream>
#include <memory>
#include <numeric>
#include <string>
#include <vector>
int main() {
  using namespace std::execution;
  std::vector<int> v(10);
  std::iota(v.begin(), v.end(), -4);
  std::for_each(par, v.begin(), v.end(), [](int &x) { x = x * 7 % 11; });
  std::sort(par_unseq, v.begin(), v.end(), std::greater<>());
  for (int x : v)
    std::cout << x << ' ';
  std::vector<int> w(v.size());
  auto end = std::transform(par, v.begin(), v.end(), w.begin(),
                            [](int x) { return x * x; });
  std::cout << (end == w.end()) << std::reduce(par, w.begin(), w.end()) << ' '
            << std::transform_reduce(seq, v.begin(), v.end(), w.begin(), 0)
            << ' '
            << std::count_if(par, v.begin(), v.end(),
                             [](int x) { return x > 0; })
            << '\n';
  std::inclusive_scan(seq, v.begin(), v.end(), w.begin());
  for (int x : w)
    std::cout << x << ' ';
  std::cout << (std::find(par, w.begin(), w.end(), w[3]) - w.begin())
            << *std::max_element(seq, w.begin(), w.end())
            << std::any_of(par, w.begin(), w.end(),
                           [](int x) { return x == 0; })
            << '\n';
  std::vector<std::string> s{"b", "a", "b", "c", "a"};
  std::stable_sort(par, s.begin(), s.end());
  s.erase(std::unique(par, s.begin(), s.end()), s.end());
  std::vector<std::string> t(s.size());
  std::copy(par, s.begin(), s.end(), t.begin());
  std::cout << t.size() << t[0] << t[2]
            << std::equal(seq, s.begin(), s.end(), t.begin())
            << std::is_execution_policy_v<
                   sequenced_policy> << std::is_execution_policy_v<int> << '\n';
  std::fill(par, w.begin(), w.end(), 3);
  std::cout << std::accumulate(w.begin(), w.end(), 0) << '\n';
}
