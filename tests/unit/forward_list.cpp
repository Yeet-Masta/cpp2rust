// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <forward_list>
#include <iostream>
#include <iterator>
#include <string>
template <class L> void show(const L &l) {
  for (const auto &x : l)
    std::cout << x << ' ';
  std::cout << "|\n";
}
struct D {
  int id;
  D(int i) : id(i) {}
  D(const D &o) : id(o.id) { std::cout << 'c'; }
  ~D() { std::cout << '~' << id; }
};
int main() {
  std::forward_list<int> a{3, 1, 2};
  show(a);
  a.push_front(9);
  a.sort();
  show(a);
  a.reverse();
  show(a);
  std::forward_list<int> b(a);
  b.merge(std::forward_list<int>{100, 200}, [](int x, int y) { return x > y; });
  show(b);
  auto it = a.insert_after(a.before_begin(), {7, 7, 8});
  std::cout << *it << '\n';
  std::cout << a.unique() << '\n';
  show(a);
  std::cout << a.remove(7) << a.remove_if([](int x) { return x > 8; }) << '\n';
  show(a);
  a.splice_after(a.before_begin(), b, b.before_begin(),
                 std::next(b.begin(), 2));
  show(a);
  show(b);
  a.splice_after(a.begin(), b);
  show(a);
  std::cout << b.empty() << (a == b) << (a < b) << (b < a) << '\n';
  a.resize(2);
  a.resize(4, 5);
  show(a);
  a.erase_after(a.begin());
  show(a);
  a.assign(3, 6);
  show(a);
  std::cout << erase_if(a, [](int) { return true; }) << a.empty() << '\n';
  std::forward_list<std::string> s;
  s.emplace_front(3, 'x');
  s.push_front("hello");
  auto t = std::move(s);
  show(t);
  std::cout << s.empty() << t.front() << '\n';
  s = t;
  t = std::move(s);
  std::swap(s, t);
  show(s);
  std::cout << std::distance(s.begin(), s.end()) << '\n';
  {
    std::forward_list<D> d;
    d.emplace_front(1);
    d.emplace_front(2);
    d.pop_front();
    d.emplace_after(d.begin(), 3);
  }
  std::cout << '\n';
}
