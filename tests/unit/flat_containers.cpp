// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <deque>
#include <flat_map>
#include <flat_set>
#include <iostream>
#include <map>
#include <string>
template <class M> void show(const M &m) {
  for (auto [k, v] : m)
    std::cout << k << '=' << v << ' ';
  std::cout << '|' << m.size() << '\n';
}
template <class S> void list(const S &s) {
  for (const auto &k : s)
    std::cout << k << ' ';
  std::cout << '|' << s.size() << '\n';
}
int main() {
  std::flat_map<std::string, int> m{{"b", 2}, {"a", 1}, {"c", 3}, {"a", 9}};
  show(m);
  m["d"] = 4;
  ++m["a"];
  show(m);
  std::cout << m.at("c") << m.contains("zz") << m.count("a") << '\n';
  try {
    m.at("zz");
  } catch (const std::out_of_range &) {
    std::cout << "out\n";
  }
  auto [it, fresh] = m.try_emplace("bb", 7);
  std::cout << it->first << it->second << fresh << '\n';
  m.insert_or_assign("bb", 8);
  m.insert({"0", 0});
  m.emplace("x", 5);
  show(m);
  m.erase("b");
  m.erase(m.begin());
  show(m);
  for (auto kv : m)
    kv.second *= 2;
  show(m);
  std::cout << m.lower_bound("b")->first << '\n';
  std::cout << std::erase_if(m, [](const auto &kv) { return kv.second > 10; })
            << '\n';
  show(m);
  auto c = std::move(m).extract();
  std::cout << c.keys.size() << c.values[0] << m.empty() << '\n';
  m.replace(std::move(c.keys), std::move(c.values));
  show(m);
  std::flat_multimap<int, char, std::greater<int>> mm{
      {1, 'a'}, {2, 'b'}, {1, 'c'}};
  mm.insert({1, 'd'});
  show(mm);
  auto r = mm.equal_range(1);
  std::cout << r.second - r.first << '\n';
  std::map<int, int> src{{1, 2}, {3, 4}};
  std::flat_map<int, int> f(src.begin(), src.end()), g{{1, 2}, {3, 5}};
  std::cout << (f == g) << (f < g) << '\n';
  swap(f, g);
  show(f);
  std::flat_map d(std::deque<int>{3, 1, 2},
                  std::deque<std::string>{"c", "a", "b"});
  show(d);
  std::cout << d.keys().front() << d.values().back() << '\n';
  std::flat_set<int> s{5, 1, 3, 1};
  list(s);
  std::cout << s.insert(4).second << s.insert(4).second << *s.lower_bound(2)
            << s.erase(1) << '\n';
  list(s);
  std::flat_multiset<std::string, std::less<>> ms{"b", "a", "b"};
  ms.emplace("a");
  list(ms);
  std::cout << ms.count("b") << ms.contains(std::string_view("c")) << '\n';
  std::flat_set t(std::sorted_unique, {1, 2, 3});
  std::cout << *t.rbegin() << (t == std::flat_set<int>{3, 2, 1}) << '\n';
}
