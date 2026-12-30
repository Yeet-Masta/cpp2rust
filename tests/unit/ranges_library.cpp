// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <array>
#include <cstdio>
#include <deque>
#include <iostream>
#include <iterator>
#include <list>
#include <map>
#include <memory>
#include <numeric>
#include <ranges>
#include <set>
#include <span>
#include <sstream>
#include <string>
#include <string_view>
#include <vector>

namespace rv = std::views;
namespace r = std::ranges;
struct P {
  std::string name;
  int age;
};
template <r::input_range R> void show(R &&x) {
  for (auto &&e : x)
    std::cout << e << " ";
  std::cout << "| ";
}

static void test_c_1() {
  std::vector<int> v{5, 3, 1, 4, 2};
  std::vector<P> p{{"bob", 30}, {"al", 25}, {"cy", 35}};
  r::sort(p, r::less{}, &P::age);
  show(p | rv::transform(&P::name));
  auto it = r::find(p, "cy", &P::name);
  std::cout << it->age << " ";
  std::cout << r::max_element(p, {}, &P::age)->name << " ";
  std::cout << r::count_if(
                   p, [](int a) { return a > 26; }, &P::age)
            << std::endl;
  auto [mn, mx] = r::minmax_element(p, {}, &P::name);
  std::cout << mn->name << mx->name << r::is_sorted(p, {}, &P::age) << "\n";
}

static void test_c_2() {
  std::vector<int> v{5, 3, 1, 4, 2};
  std::vector<std::vector<int>> n{{1, 2}, {}, {3}};
  show(n | rv::join);
  show(rv::iota(1) | rv::filter([](int x) { return x % 3 == 0; }) |
       rv::take(4));
  show(rv::single(42));
  show(rv::empty<int>);
  std::string s = "a,bb,,c";
  for (auto w : s | rv::split(',')) {
    std::cout << "[" << std::string_view(w.begin(), w.end()) << "]";
  }
  show(v | rv::take_while([](int x) { return x != 4; }));
  show(v | rv::drop_while([](int x) { return x != 4; }));
  std::deque<int> d(v.begin(), v.end());
  show(d | rv::reverse | rv::drop(1));
  std::cout << std::endl;
}

static void test_c_3() {
  std::vector<int> v{5, 3, 1, 4, 2};
  std::map<std::string, int> m{{"x", 1}, {"y", 2}};
  for (const auto &[k, val] :
       m | rv::filter([](const auto &e) { return e.second > 1; }))
    std::cout << k << val;
  show(m | rv::keys);
  show(m | rv::values);
  for (int &x : m | rv::values)
    x *= 10;
  show(rv::values(m));
  std::vector<std::pair<int, std::string>> pr{{1, "a"}, {2, "b"}};
  show(pr | rv::elements<1>);
  std::span<int> sp(v);
  show(sp | rv::take(2));
  show(rv::counted(v.begin() + 1, 2));
  auto c = rv::iota(0, 5) | rv::common;
  std::cout << std::accumulate(c.begin(), c.end(), 0) << std::endl;
}

static void test_c_4() {
  std::vector<int> v{5, 3, 1, 4, 2};
  auto sub = r::subrange(v.begin(), v.begin() + 3);
  r::sort(sub);
  show(v);
  auto [b, e] = sub;
  std::cout << e - b << " ";
  std::cout << r::size(v) << r::empty(v) << *r::data(v) << " ";
  r::reverse(v);
  show(v);
  auto res = r::remove_if(v, [](int x) { return x < 3; });
  v.erase(res.begin(), res.end());
  show(v);
  r::fill(v, 7);
  show(v);
  std::vector<int> o(3);
  r::transform(v, o.begin(), [](int x) { return x + 1; });
  show(o);
  r::transform(v, o, o.begin(), std::plus<>{});
  show(o);
  std::cout << r::equal(v, o) << r::any_of(v, [](int x) { return x == 7; })
            << r::all_of(o, [](int x) { return x > 14; })
            << r::none_of(o, [](int x) { return x; }) << std::endl;
  std::vector<std::unique_ptr<int>> u;
  u.push_back(std::make_unique<int>(3));
  u.push_back(std::make_unique<int>(1));
  r::sort(u, {}, [](auto &x) { return *x; });
  show(u | rv::transform([](auto &x) { return *x; }));
  auto t = r::min(std::vector<int>{4, 2, 9});
  std::cout << t << r::max({3, 8}) << "\n";
}

int main() {
  test_c_1();
  test_c_2();
  test_c_3();
  test_c_4();
  return 0;
}
