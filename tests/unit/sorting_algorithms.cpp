// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <functional>
#include <iostream>
#include <iterator>
#include <numeric>
#include <string>
#include <vector>
template <class X> static void P(const X &x) { std::cout << x << ' '; }
template <class C> static void show(const C &c) {
  std::cout << '[';
  for (auto &x : c)
    std::cout << x << ' ';
  std::cout << "]\n";
}
template <class T>
static void run(const std::vector<T> &values, const T &last) {
  {
    std::vector<T> v = values, o(v.size()), w;
    std::partial_sort_copy(v.begin(), v.end(), o.begin(), o.begin() + 3);
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::is_heap(v.begin(), v.end()));
    P(std::is_heap_until(v.begin(), v.end()) - v.begin());
    P(std::is_sorted(v.begin(), v.end()));
    P(std::is_sorted_until(v.begin(), v.end()) - v.begin());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    v.erase(std::unique(v.begin(), v.end()), v.end());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::unique_copy(v.begin(), v.end(), std::back_inserter(o));
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::adjacent_find(v.begin(), v.end()) - v.begin());
    P(std::adjacent_find(v.begin(), v.end(), std::less<>()) - v.begin());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::search(v.begin(), v.end(), v.begin() + 1, v.begin() + 3) -
      v.begin());
    P(std::find_end(v.begin(), v.end(), v.begin() + 1, v.begin() + 3) -
      v.begin());
    P(std::search_n(v.begin(), v.end(), 2, v[1]) - v.begin());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::search(v.begin(), v.end(),
                  std::boyer_moore_searcher(v.begin() + 1, v.begin() + 3)) -
      v.begin());
    P(std::search(v.begin(), v.end(),
                  std::default_searcher(v.begin() + 1, v.begin() + 3)) -
      v.begin());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::find_first_of(v.begin(), v.end(), v.begin() + 2, v.begin() + 3) -
      v.begin());
    P(std::is_permutation(v.begin(), v.end(), v.rbegin()));
    P(std::is_permutation(v.begin(), v.end(), o.begin(), o.end()));
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(*std::max_element(v.begin(), v.end()));
    P(*std::min_element(v.begin(), v.end()));
    auto p = std::minmax_element(v.begin(), v.end());
    P(*p.first);
    P(*p.second);
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::lexicographical_compare(v.begin(), v.end(), o.begin(), o.end()));
    P((std::lexicographical_compare_three_way(v.begin(), v.end(), o.begin(),
                                              o.end()) < 0));
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::max(v[0], v[1]));
    P(std::min({v[0], v[1], v[2]}));
    P(std::clamp(v[0], v[1], v[2] < v[1] ? v[1] : v[2]));
    auto m = std::minmax(v[0], v[1]);
    P(m.first);
    auto l = std::minmax({v[0], v[1], v[2]});
    P(l.second);
    show(v);
    show(o);
    show(w);
  }
}
int main() {
  run<std::string>({"d", "b", "b", "a", "e", "c"}, "z");
  run<int>({4, 2, 2, 1, 5, 3}, 9);
}
