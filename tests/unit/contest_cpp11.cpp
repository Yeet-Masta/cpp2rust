// ADDITIONAL_COMPILE_FLAGS: -std=c++11
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A program that includes the whole library and uses its namespace.

#include <bits/stdc++.h>
using namespace std;
#define FOR(i, a, b) for (int i = (a); i < (b); ++i)
#define all(x) (x).begin(), (x).end()
typedef long long ll;
typedef pair<int, int> pii;
const int MOD = 1e9 + 7, INF = 0x3f3f3f3f, N = 1e5 + 5;
struct DSU {
  vector<int> p, r;
  DSU(int n) : p(n), r(n, 1) { iota(all(p), 0); }
  int find(int x) { return p[x] == x ? x : p[x] = find(p[x]); }
  bool unite(int a, int b) {
    a = find(a), b = find(b);
    if (a == b)
      return false;
    if (r[a] < r[b])
      swap(a, b);
    p[b] = a;
    r[a] += r[b];
    return true;
  }
};
ll power(ll b, ll e) {
  ll r = 1;
  for (b %= MOD; e; e >>= 1, b = b * b % MOD)
    if (e & 1)
      r = r * b % MOD;
  return r;
}
struct Edge {
  int u, v, w;
  bool operator<(const Edge &o) const { return w < o.w; }
};
int dist_[N];
vector<pii> g[N];
int trie[N][26], cnt_;
void dijkstra(int s) {
  memset(dist_, 0x3f, sizeof dist_);
  priority_queue<pii, vector<pii>, greater<pii>> q;
  q.emplace(dist_[s] = 0, s);
  while (!q.empty()) {
    int d, u;
    tie(d, u) = q.top();
    q.pop();
    if (d > dist_[u])
      continue;
    for (auto &e : g[u])
      if (d + e.second < dist_[e.first])
        q.emplace(dist_[e.first] = d + e.second, e.first);
  }
}
template <class T> struct BIT {
  vector<T> t;
  BIT(int n) : t(n + 1) {}
  void add(int i, T v) {
    for (++i; i < (int)t.size(); i += i & -i)
      t[i] += v;
  }
  T sum(int i) {
    T s = 0;
    for (; i; i &= i - 1)
      s += t[i];
    return s;
  }
};
int main() {
  ios::sync_with_stdio(false);
  cin.tie(nullptr);
  istringstream in("4 5\n1 2 7\n2 3 1\n1 3 9\n3 4 2\n1 4 20\n");
  int n, m;
  in >> n >> m;
  vector<Edge> es;
  FOR(i, 0, m) {
    Edge e;
    in >> e.u >> e.v >> e.w;
    es.push_back(e);
    g[e.u].push_back({e.v, e.w});
    g[e.v].emplace_back(e.u, e.w);
  }
  sort(all(es));
  DSU d(n + 1);
  ll mst = 0;
  for (auto &e : es)
    if (d.unite(e.u, e.v))
      mst += e.w;
  cout << mst << endl;
  dijkstra(1);
  FOR(i, 1, n + 1) cout << dist_[i] << " \n"[i == n];
  cout << power(2, 100) << ' ' << power(3, MOD - 2) * 3 % MOD << '\n';
  BIT<ll> b(10);
  FOR(i, 0, 10) b.add(i, i * i);
  cout << b.sum(10) - b.sum(5) << '\n';
  for (string s : {"abc", "abd", "b"}) {
    int u = 0;
    for (char c : s) {
      int &x = trie[u][c - 'a'];
      if (!x)
        x = ++cnt_;
      u = x;
    }
  }
  cout << cnt_ << '\n';
  string s = "banana";
  map<char, int> f;
  for (char c : s)
    f[c]++;
  for (auto it = f.rbegin(); it != f.rend(); ++it)
    cout << it->first << it->second;
  cout << '\n';
  do {
  } while (next_permutation(all(s)) && s < "bn");
  cout << s << '\n';
  vector<int> v{5, 3, 9, 3};
  sort(all(v));
  v.erase(unique(all(v)), v.end());
  cout << lower_bound(all(v), 5) - v.begin() << __builtin_popcount(255)
       << __gcd(12, 18) << '\n';
  multiset<int> ms{4, 4, 2};
  ms.erase(ms.find(4));
  cout << ms.size() << *ms.rbegin() << '\n';
  bitset<10> bb(37);
  cout << bb << ' ' << bb.count() << '\n';
  cout << fixed << setprecision(3) << acos(-1.0) << ' ' << hypot(3, 4) << '\n';
  deque<int> dq;
  dq.push_front(1);
  dq.push_back(2);
  cout << dq.front() + dq.back() << '\n';
  unordered_map<string, vector<int>> um;
  um["k"].push_back(3);
  cout << um["k"][0] << um.count("z") << '\n';
  function<int(int)> fib = [&](int k) {
    return k < 2 ? k : fib(k - 1) + fib(k - 2);
  };
  cout << fib(15) << '\n';
  int arr[] = {3, 1, 2};
  sort(begin(arr), end(arr), [](int a, int b) { return a > b; });
  copy(begin(arr), end(arr), ostream_iterator<int>(cout, ","));
  cout << '\n';
  cout << to_string(3.5) + "x" << stoll("123456789012")
       << accumulate(all(v), 0LL) << '\n';
  string line;
  stringstream ss("a b\nc d");
  while (getline(ss, line))
    cout << '[' << line << ']';
  cout << INF << '\n';
  mt19937 rng(5);
  cout << rng() << '\n';
}
