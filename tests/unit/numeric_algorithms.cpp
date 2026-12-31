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
    P(std::reduce(v.begin(), v.end()));
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::reduce(v.begin(), v.end(), last, std::plus<>()));
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::transform_reduce(v.begin(), v.end(), v.begin(), 0, std::plus<>(),
                            std::equal_to<>()));
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    P(std::transform_reduce(v.begin(), v.end(), last, std::plus<>(),
                            [](const T &x) { return x + x; }));
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::inclusive_scan(v.begin(), v.end(), o.begin());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::inclusive_scan(v.begin(), v.end(), o.begin(), std::plus<>());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::inclusive_scan(v.begin(), v.end(), o.begin(), std::plus<>(), last);
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::exclusive_scan(v.begin(), v.end(), o.begin(), last);
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::exclusive_scan(v.begin(), v.end(), o.begin(), last, std::plus<>());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::transform_inclusive_scan(v.begin(), v.end(), o.begin(), std::plus<>(),
                                  [](const T &x) { return x + x; });
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::transform_inclusive_scan(
        v.begin(), v.end(), o.begin(), std::plus<>(),
        [](const T &x) { return x + x; }, last);
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::transform_exclusive_scan(v.begin(), v.end(), o.begin(), last,
                                  std::plus<>(),
                                  [](const T &x) { return x + x; });
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::partial_sum(v.begin(), v.end(), o.begin());
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::partial_sum(v.begin(), v.end(), o.begin(),
                     [](const T &a, const T &b) { return b + a; });
    show(v);
    show(o);
    show(w);
  }
  {
    std::vector<T> v = values, o(v.size()), w;
    std::adjacent_difference(v.begin(), v.end(), o.begin(), std::plus<>());
    show(v);
    show(o);
    show(w);
  }
}
int main() {
  run<std::string>({"d", "b", "b", "a", "e", "c"}, "z");
  run<int>({4, 2, 2, 1, 5, 3}, 9);
}
