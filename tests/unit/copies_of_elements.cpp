// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>
#include <deque>
#include <iostream>
#include <list>
#include <memory>
#include <optional>
#include <string>
#include <tuple>
#include <vector>
struct P {
  int x;
  std::string s;
  bool operator<(const P &o) const { return x < o.x; }
};
template <class T> int copies(T a, T b) {
  std::list<T> l{a, b};
  std::vector<T> v(l.begin(), l.end());
  v.reserve(64);
  v.assign(l.begin(), l.end());
  v.assign(l.rbegin(), l.rend());
  v.insert(v.begin() + 1, l.begin(), l.end());
  T &r = v[0];
  v.push_back(r);
  v.emplace_back(r);
  const T &c = r;
  v.emplace_back(c);
  v.emplace_back(std::move(r));
  v.insert(v.begin(), b);
  v.insert(v.end(), 2, a);
  std::deque<T> d(v.begin(), v.end());
  std::pair<T, T> p(l.front(), l.back());
  std::optional<T> o(p.first);
  o = p.second;
  std::tuple<T, int> t(*o, 1);
  std::vector<std::pair<T, int>> w;
  w.emplace_back(a, 1);
  w.emplace_back(std::get<0>(t), 2);
  auto sp = std::make_shared<T>(a);
  T arr[2] = {a, *sp};
  std::swap(arr[0], arr[1]);
  return int(v.size() + d.size() + w.size());
}
int main() {
  std::cout << copies<std::string>("a", "b")
            << copies(std::array<int, 2>{1, 2}, {})
            << copies(P{1, "p"}, P{2, "q"}) << '\n';
}
