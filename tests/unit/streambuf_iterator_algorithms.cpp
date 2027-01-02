// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Algorithms that read from a stream buffer.
#include <algorithm>
#include <cstdio>
#include <iostream>
#include <iterator>
#include <sstream>
#include <vector>
int main() {
  std::istringstream in("hello world");
  typedef std::istreambuf_iterator<char> In;
  In it = std::find(In(in), In(), 'w');
  std::cout << (it != In()) << *it << '\n';
  std::ostringstream out;
  std::copy(it, In(), std::ostreambuf_iterator<char>(out));
  std::cout << out.str() << '\n';
  std::istringstream n("1 2 3 4");
  std::vector<int> v;
  std::copy(std::istream_iterator<int>(n), std::istream_iterator<int>(),
            std::back_inserter(v));
  std::vector<bool> b{true, false, true};
  std::vector<bool> c(3);
  std::copy(b.begin(), b.end(), c.begin());
  std::cout << v.size() << (std::find(c.begin(), c.end(), false) - c.begin())
            << '\n';
}
