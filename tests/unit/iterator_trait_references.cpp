// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References to const of iterator_traits.
#include <cstdio>
#include <iterator>
#include <string>
#include <vector>
int main() {
  std::string s = "abcde";
  std::string::const_iterator ci = s.begin();
  std::iterator_traits<std::string::const_iterator>::reference r1(ci[1]);
  std::iterator_traits<const char *>::reference r2 = ci[2];
  std::string::const_reference r3 = ci[3];
  std::vector<int> v{1, 2, 3};
  std::vector<int>::const_iterator cv = v.begin();
  std::iterator_traits<std::vector<int>::const_iterator>::reference q = cv[1];
  std::iterator_traits<std::vector<int>::const_iterator>::pointer p = &cv[2];
  s[1] = 'B';
  v[1] = 20;
  printf("%c %c %c %d %d\n", r1, r2, r3, q, *p);
}
