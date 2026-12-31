// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <iostream>
#include <string>
#include <vector>
struct Noisy {
  int v = 3;
  Noisy() { std::cout << '+'; }
  ~Noisy() { std::cout << '-'; }
};
template <class T> T total(T *p, int n) {
  T s{};
  for (int i = 0; i < n; ++i)
    s += p[i];
  return s;
}
int main() {
  int n;
  n = 5;
  int a[n];
  for (int i = 0; i < n; ++i)
    a[i] = (i * 7) % 5;
  std::sort(a, a + n);
  for (int x : a)
    std::cout << x << ' ';
  std::cout << total(a, n) << '\n';
  std::string s[n];
  s[1] = "one";
  s[4] += "four";
  for (auto &t : s)
    std::cout << '[' << t << ']';
  std::cout << '\n';
  {
    Noisy many[3 + (n > 4)];
    std::cout << many[2].v;
  }
  std::cout << '\n';
  int m = 3;
  long long dp[n][m];
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < m; ++j)
      dp[i][j] = i || j ? (i ? dp[i - 1][j] : 0) + (j ? dp[i][j - 1] : 0) : 1;
  std::cout << dp[n - 1][m - 1] << ' ' << sizeof(dp) << '\n';
  for (auto &row : dp)
    std::cout << row[1] << ' ';
  std::cout << '\n';
  std::vector<int> g[n];
  g[2].push_back(4);
  g[2].push_back(5);
  std::cout << g[2].size() << g[0].size() << '\n';
  auto f = [&](int i) { return a[i] + n; };
  std::cout << f(2) << '\n';
  std::vector<int> v(a, a + sizeof(a) / sizeof(a[0]));
  std::cout << v.size() << *std::max_element(a, a + n) << '\n';
  bool seen[n + 1];
  std::fill(seen, seen + n + 1, false);
  seen[n] = true;
  std::cout << std::count(seen, seen + n + 1, true) << '\n';
}
