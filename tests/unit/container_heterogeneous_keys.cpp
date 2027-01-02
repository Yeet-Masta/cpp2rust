// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Accesses with other types of keys, and comparisons that throw.
#include <compare>
#include <deque>
#include <iostream>
#include <list>
#include <map>
#include <queue>
#include <set>
#include <stack>
#include <unordered_map>
struct H {
  size_t operator()(int v) const { return v / 2; }
};
static int calls;
struct Throws {
  bool operator()(int a, int b) const {
    if (++calls > 5)
      throw 1;
    return a < b;
  }
};
int main() {
  std::map<int, std::string> m{{1, "a"}, {2, "b"}, {3, "c"}};
  auto n = m.extract(2);
  n.key() = 5;
  auto it = m.insert(m.begin(), std::move(n));
  std::cout << it->first << it->second << m.size() << n.empty() << '\n';
  it = m.try_emplace(m.begin(), 5, "x");
  std::cout << it->second;
  it = m.insert_or_assign(m.end(), 5, "y");
  std::cout << it->second << '\n';
  std::unordered_multimap<int, int> um;
  um.reserve(3);
  auto i1 = um.insert({0, 0});
  auto i2 = um.insert(i1, {0, 2});
  std::cout << (i2 == std::next(i1));
  std::pair<const int, int> p(0, 1);
  i2 = um.insert(i1, p);
  std::cout << (i2 == std::next(i1));
  auto un = um.extract(i2);
  i2 = um.insert(i1, std::move(un));
  std::cout << i2->second << um.size() << '\n';
  std::unordered_map<int, int> uu;
  uu.insert(uu.begin(), std::make_pair(1L, 2L));
  uu.try_emplace(uu.begin(), 4, 5);
  uu.insert_or_assign(uu.begin(), 1, 7);
  std::cout << uu[1] << uu[4] << '\n';
  std::list<int> l{5, 6, 7, 1, 2, 3, 9, 8};
  try {
    l.sort(Throws());
  } catch (int) {
    std::cout << "thrown ";
  }
  std::cout << l.size() << '\n';
  std::stack<int> s1, s2;
  s1.push(1);
  std::cout << (s1 < s2) << (s1 >= s2) << (s1 > s2) << (s1 <= s2);
  std::queue<int> q1, q2;
  q2.push(1);
  std::cout << (q1 != q2) << (q1 <= q2) << '\n';
  std::deque<int> d;
  try {
    d.resize(size_t(-1));
  } catch (const std::length_error &) {
    std::cout << "length_error\n";
  }
  std::cout << ((q1 <=> q2) < 0) << ((d.crbegin() <=> d.rbegin()) == 0)
            << std::erase_if(m, [](auto &e) { return e.first > 1; }) << m.size()
            << "\n";
  std::set<int> a{1}, b{2, 3};
  a.swap(b);
  std::cout << a.size() << b.size() << '\n';
}
