// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <array>
#include <deque>
#include <iostream>
#include <list>
#include <string>
#include <tuple>
#include <utility>
#include <vector>
template <class T> static void run(std::vector<T> v) {
  const T x = v[1];
  std::cout << std::find(v.begin(), v.end(), x) - v.begin()
            << std::count(v.begin(), v.end(), x);
  std::cout << std::max_element(v.begin(), v.end()) - v.begin()
            << std::min_element(v.begin(), v.end()) - v.begin();
  std::cout << (v[0] < v[1]) << (v[0] == v[2]) << (v[1] >= v[2])
            << (std::min(v[0], v[1]) == v[0]);
  std::sort(v.begin(), v.end());
  v.erase(std::unique(v.begin(), v.end()), v.end());
  std::cout << v.size() << std::binary_search(v.begin(), v.end(), x)
            << (std::max(v[0], v[1]) == v[1]) << '\n';
}
int main() {
  using S = std::string;
  run<std::vector<int>>({{3, 1}, {2}, {3, 1}, {}});
  run<std::vector<S>>({{"b"}, {"a", "c"}, {"b"}, {"a"}});
  run<std::pair<S, int>>({{"b", 1}, {"a", 9}, {"b", 1}, {"a", 2}});
  run<std::pair<int, S>>({{2, "x"}, {1, "z"}, {2, "x"}, {1, "y"}});
  run<std::array<S, 2>>({{"b", "a"}, {"a", "b"}, {"b", "a"}, {"", "z"}});
  run<std::array<int, 2>>({{2, 1}, {1, 2}, {2, 1}, {0, 5}});
  run<std::tuple<S, int>>({{"b", 1}, {"a", 9}, {"b", 1}, {"a", 2}});
  run<std::deque<S>>({{"b"}, {"a", "c"}, {"b"}, {"a"}});
  run<std::list<int>>({{3, 1}, {2}, {3, 1}, {}});
  run<std::vector<std::pair<S, S>>>(
      {{{"b", "c"}}, {{"a", "c"}}, {{"b", "c"}}, {}});
}
