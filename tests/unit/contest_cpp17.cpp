// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Algorithms of programming contests, with the whole library.

#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
typedef unsigned long long ull;
typedef long double ld;
typedef vector<vector<ll>> Mat;
Mat mul(const Mat &a, const Mat &b, ll m) {
  Mat c(a.size(), vector<ll>(b[0].size()));
  for (size_t i = 0; i < a.size(); i++)
    for (size_t k = 0; k < b.size(); k++)
      if (a[i][k])
        for (size_t j = 0; j < b[0].size(); j++)
          c[i][j] = (c[i][j] + a[i][k] * b[k][j]) % m;
  return c;
}
struct Pt {
  ll x, y;
  Pt operator-(const Pt &o) const { return {x - o.x, y - o.y}; }
  ll cross(const Pt &o) const { return x * o.y - y * o.x; }
  bool operator<(const Pt &o) const {
    return make_pair(x, y) < make_pair(o.x, o.y);
  }
};
vector<Pt> hull(vector<Pt> p) {
  sort(p.begin(), p.end());
  int k = 0, n = p.size();
  vector<Pt> h(2 * n);
  for (int i = 0; i < n; h[k++] = p[i++])
    while (k >= 2 && (h[k - 1] - h[k - 2]).cross(p[i] - h[k - 1]) <= 0)
      k--;
  for (int i = n - 1, t = k + 1; i > 0; h[k++] = p[--i])
    while (k >= t && (h[k - 1] - h[k - 2]).cross(p[i - 1] - h[k - 1]) <= 0)
      k--;
  h.resize(k - 1);
  return h;
}
struct Dinic {
  struct E {
    int to;
    ll c;
  };
  vector<E> e;
  vector<vector<int>> g;
  vector<int> lv, it;
  Dinic(int n) : g(n) {}
  void add(int u, int v, ll c) {
    g[u].push_back(e.size());
    e.push_back({v, c});
    g[v].push_back(e.size());
    e.push_back({u, 0});
  }
  bool bfs(int s, int t) {
    lv.assign(g.size(), -1);
    lv[s] = 0;
    queue<int> q({s});
    while (q.size()) {
      int u = q.front();
      q.pop();
      for (int i : g[u])
        if (e[i].c && lv[e[i].to] < 0)
          lv[e[i].to] = lv[u] + 1, q.push(e[i].to);
    }
    return lv[t] >= 0;
  }
  ll dfs(int u, int t, ll f) {
    if (u == t)
      return f;
    for (int &i = it[u]; i < (int)g[u].size(); i++) {
      int id = g[u][i];
      if (e[id].c && lv[e[id].to] == lv[u] + 1)
        if (ll d = dfs(e[id].to, t, min(f, e[id].c))) {
          e[id].c -= d;
          e[id ^ 1].c += d;
          return d;
        }
    }
    return 0;
  }
  ll flow(int s, int t) {
    ll r = 0;
    while (bfs(s, t)) {
      it.assign(g.size(), 0);
      while (ll f = dfs(s, t, LLONG_MAX))
        r += f;
    }
    return r;
  }
};
vector<int> zf(const string &s) {
  int n = s.size();
  vector<int> z(n);
  for (int i = 1, l = 0, r = 0; i < n; i++) {
    if (i < r)
      z[i] = min(r - i, z[i - l]);
    while (i + z[i] < n && s[z[i]] == s[i + z[i]])
      z[i]++;
    if (i + z[i] > r)
      l = i, r = i + z[i];
  }
  return z;
}
ll memo[20][2][200];
ll digit(const string &s, int i, int tight, int sum) {
  if (i == (int)s.size())
    return sum % 7 == 0;
  ll &r = memo[i][tight][sum];
  if (~r)
    return r;
  r = 0;
  for (int d = 0, m = tight ? s[i] - '0' : 9; d <= m; d++)
    r += digit(s, i + 1, tight && d == m, sum + d);
  return r;
}
struct LCA {
  vector<vector<int>> up, g;
  vector<int> d;
  LCA(int n) : up(5, vector<int>(n)), g(n), d(n) {}
  void dfs(int u, int p) {
    up[0][u] = p;
    for (int k = 1; k < 5; k++)
      up[k][u] = up[k - 1][up[k - 1][u]];
    for (int v : g[u])
      if (v != p)
        d[v] = d[u] + 1, dfs(v, u);
  }
  int lca(int a, int b) {
    if (d[a] < d[b])
      swap(a, b);
    for (int k = 4; ~k; k--)
      if (d[a] - (1 << k) >= d[b])
        a = up[k][a];
    if (a == b)
      return a;
    for (int k = 4; ~k; k--)
      if (up[k][a] != up[k][b])
        a = up[k][a], b = up[k][b];
    return up[0][a];
  }
};
int main() {
  Mat r = {{1, 0}, {0, 1}}, b = {{1, 1}, {1, 0}};
  for (ll e = 90; e; e >>= 1, b = mul(b, b, 1e9 + 7))
    if (e & 1)
      r = mul(r, b, 1e9 + 7);
  printf("%lld\n", r[0][1]);
  auto h = hull({{0, 0}, {4, 0}, {4, 4}, {0, 4}, {2, 2}, {2, 0}});
  printf("%zu %lld,%lld\n", h.size(), h[2].x, h[2].y);
  Dinic d(6);
  int es[][3] = {{0, 1, 16}, {0, 2, 13}, {1, 2, 10}, {2, 1, 4},  {1, 3, 12},
                 {3, 2, 9},  {2, 4, 14}, {4, 3, 7},  {3, 5, 20}, {4, 5, 4}};
  for (auto &x : es)
    d.add(x[0], x[1], x[2]);
  printf("%lld\n", d.flow(0, 5));
  for (int z : zf("aabxaabxcaabxaabxay"))
    printf("%d ", z);
  puts("");
  memset(memo, -1, sizeof memo);
  printf("%lld\n", digit("123456789012", 0, 1, 0));
  LCA l(7);
  for (int i = 1; i < 7; i++)
    l.g[(i - 1) / 2].push_back(i), l.g[i].push_back((i - 1) / 2);
  l.dfs(0, 0);
  printf("%d %d %d\n", l.lca(3, 4), l.lca(3, 6), l.lca(1, 3));
  ll lo = 0, hi = 1e18;
  while (lo < hi) {
    ll m = lo + (hi - lo + 1) / 2;
    if ((__int128)m * m <= (__int128)999999999999LL * 1000000)
      lo = m;
    else
      hi = m - 1;
  }
  printf("%lld\n", lo);
  ld x = sqrtl(2.0L);
  cout << setprecision(12) << x << ' ' << (ull)-1 << endl;
  vector<bool> sv(50, true);
  int c = 0;
  for (int i = 2; i < 50; i++)
    if (sv[i]) {
      c++;
      for (int j = i * i; j < 50; j += i)
        sv[j] = false;
    }
  cout << c << endl;
  string s;
  int n, tot = 0;
  while (cin >> n)
    tot += n;
  cout << tot << endl;
  regex re("(\\w+)@(\\w+)");
  smatch m;
  s = "me@home";
  if (regex_match(s, m, re))
    cout << m[2] << endl;
  set<pair<int, int>, greater<>> sp{{1, 2}, {3, 4}};
  auto [p, q] = *sp.begin();
  cout << p + q << endl;
  array<int, 5> ar{5, 3, 1};
  nth_element(ar.begin(), ar.begin() + 2, ar.end());
  cout << ar[2] << ' ' << *max_element(ar.begin(), ar.end()) << ' '
       << count_if(ar.begin(), ar.end(), [](int v) { return v & 1; }) << endl;
  cerr << "done\n";
  return 0;
}
