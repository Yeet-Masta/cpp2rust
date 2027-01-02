// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Global operators and those of the elements of containers.
#include <algorithm>
#include <cstdio>
#include <set>
#include <string>
#include <utility>
#include <vector>
typedef std::pair<int, int> P;
bool operator<(const P &a, const P &b) { return a.first < b.first; }
bool operator==(const std::string &a, const std::string &b) { return true; }
template <class T>
bool operator!=(const std::vector<T> &, const std::vector<T> &) {
  return false;
}
struct S {
  int v;
};
bool operator<(const S &a, const S &b) { return a.v > b.v; }
S operator+(const S &a, const S &b) { return {a.v + b.v}; }
int main() {
  std::multiset<P> s;
  P p(1, 2);
  s.insert(p);
  p.second = 1;
  s.insert(p);
  printf("%d\n", s.begin()->second);
  std::vector<std::string> v{"a", "b"};
  printf("%d\n", (int)(std::find(v.begin(), v.end(), "b") - v.begin()));
  printf("%d\n",
         (int)(std::find(v.begin(), v.end(), std::string("b")) - v.begin()));
  std::set<S> t{{1}, {2}};
  printf("%d\n", t.begin()->v);
}
