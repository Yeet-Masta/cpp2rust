// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Global operators that the standard library does not find.
#include <algorithm>
#include <cstdio>
#include <functional>
#include <map>
#include <set>
#include <utility>
#include <vector>
typedef std::pair<int, int> P;
// Not found by std::less, which looks in the namespace of its arguments.
bool operator<(const P &a, const P &b) {
  printf("called\n");
  return a.first < b.first;
}
bool operator==(const std::vector<int> &a, const std::vector<int> &b) {
  printf("called ==\n");
  return true;
}
int main() {
  std::set<P> s;
  for (int i = 3; i > 0; --i)
    s.insert(P(1, i));
  printf("%zu %d\n", s.size(), s.begin()->second);
  std::vector<P> v{P(1, 3), P(1, 2), P(1, 1)};
  std::sort(v.begin(), v.end());
  printf("%d\n", v[0].second);
  printf("%d\n", std::max(P(1, 1), P(1, 2)).second);
  printf("%d\n", (int)std::less<P>()(P(1, 1), P(1, 2)));
  std::map<P, int> m;
  m[P(1, 1)] = 1;
  m[P(1, 2)] = 2;
  printf("%zu\n", m.size());
  std::vector<std::vector<int>> w{{1}, {2}};
  printf("%d\n",
         (int)(std::find(w.begin(), w.end(), std::vector<int>{2}) - w.begin()));
  printf("%d\n", (int)(P(1, 1) < P(1, 2)));
}
