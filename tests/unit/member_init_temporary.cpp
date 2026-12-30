// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <iterator>
#include <string>
#include <vector>
template <class It> struct X {
  std::vector<int> v;
  long n;
  X(It a, It b) : v(3), n(std::distance(a, b)) {}
};
int main() {
  std::string s = "abc";
  X<std::string::const_iterator> x(s.begin(), s.end());
  printf("%ld\n", x.n);
  X<const char *> y(s.data(), s.data() + 2);
  printf("%ld\n", y.n);
}
