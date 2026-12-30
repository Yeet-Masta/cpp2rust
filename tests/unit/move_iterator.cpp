// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <iostream>
#include <iterator>
#include <list>
#include <memory>
#include <numeric>
#include <string>
#include <vector>
void construct_and_compare() {
  std::vector<std::string> a{"x", "yy", "zzz"};
  std::move_iterator<std::vector<std::string>::iterator> it(a.begin());
  std::string s = *it;
  ++it;
  std::vector<std::string> b(std::make_move_iterator(a.begin() + 1),
                             std::make_move_iterator(a.end()));
  std::cout << s << b.size() << b[1] << (a[0].empty()) << a[2].size()
            << (it == std::make_move_iterator(a.begin() + 1)) << it->size()
            << '\n';
}

int main() {
  construct_and_compare();
  std::vector<std::unique_ptr<int>> v;
  for (int i = 0; i < 4; i++)
    v.push_back(std::make_unique<int>(i));
  std::vector<std::unique_ptr<int>> w(std::make_move_iterator(v.begin()),
                                      std::make_move_iterator(v.end()));
  std::cout << w.size() << *w[3] << (v[0] == nullptr) << '\n';
  std::list<std::string> l{"aa", "bb", "cc"};
  std::vector<std::string> d;
  d.reserve(5);
  d.insert(d.end(), std::make_move_iterator(l.begin()),
           std::make_move_iterator(l.end()));
  d.assign(std::make_move_iterator(d.begin()),
           std::make_move_iterator(d.begin()));
  std::copy(std::make_move_iterator(l.begin()),
            std::make_move_iterator(l.end()), std::back_inserter(d));
  std::cout << d.size() << l.front().empty() << '\n';
  std::vector<std::string> s{"p", "q", "r"};
  auto b = std::make_move_iterator(s.begin()),
       e = std::make_move_iterator(s.end());
  std::cout << (e - b) << (b < e) << (b != e) << b->size() << (b + 1)->size()
            << '\n';
  std::string t =
      std::accumulate(b, e, std::string("="),
                      [](std::string a, std::string &&x) { return a + x; });
  std::cout << t << '\n';
  std::string u = b[2];
  std::cout << u << s[2].size() << '\n';
}
