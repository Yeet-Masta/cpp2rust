// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The whole library of C++23, and its namespace.

#include <bits/stdc++.h>
using namespace std;

int main() {
  vector<int> v{3, 1, 2};
  ranges::sort(v);
  map<string, int> count;
  count["a"]++;
  printf("%d %d %d\n", v[0], __gcd(12, 18), count["a"] + __lg(1000));
  return 0;
}
