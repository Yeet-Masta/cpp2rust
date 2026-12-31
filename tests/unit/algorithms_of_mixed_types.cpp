// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <iostream>
#include <string>
#include <vector>
int main() {
  std::vector<std::string> v(3);
  std::fill(v.begin(), v.end(), "ab");
  std::cout << v[2] << '\n';
  std::vector<double> d(2);
  std::fill(d.begin(), d.end(), 1);
  std::cout << d[1] << '\n';
  std::replace(v.begin(), v.end(), std::string("ab"), std::string("q"));
  std::fill_n(v.begin(), 1, "z");
  std::cout << v[0] << v[1] << '\n';
  std::vector<int> a{1, 2, 3};
  std::vector<long> b(3);
  std::copy(a.begin(), a.end(), b.begin());
  std::vector<std::string> s;
  const char *w[] = {"x", "yy"};
  std::copy(w, w + 2, std::back_inserter(s));
  s.assign(w, w + 2);
  std::cout << b[2] << s[1] << s.size() << '\n';
  std::cout << std::binary_search(s.begin(), s.end(), "x")
            << (std::lower_bound(s.begin(), s.end(), "y") - s.begin())
            << std::equal(a.begin(), a.end(), b.begin())
            << (std::remove(s.begin(), s.end(), "x") - s.begin()) << '\n';
}
