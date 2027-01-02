// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Modular arithmetic, output of containers and 128-bit integers.

#pragma GCC optimize("O3,unroll-loops")
#pragma GCC target("avx2,popcnt")
#include <bits/stdc++.h>
using namespace std;
using u128 = unsigned __int128;
template <class A, class B>
ostream &operator<<(ostream &o, const pair<A, B> &p) {
  return o << '(' << p.first << ", " << p.second << ')';
}
template <class T> ostream &operator<<(ostream &o, const vector<T> &v) {
  o << '[';
  for (size_t i = 0; i < v.size(); ++i)
    o << (i ? ", " : "") << v[i];
  return o << ']';
}
template <class T, class... A> void print(const T &t, const A &...a) {
  cout << t;
  ((cout << ' ' << a), ...);
  cout << '\n';
}
string str(u128 x) {
  string s;
  do
    s += '0' + (int)(x % 10);
  while (x /= 10);
  reverse(s.begin(), s.end());
  return s;
}
constexpr int P = 998244353;
struct mint {
  int v;
  mint(long long x = 0) : v((x % P + P) % P) {}
  mint &operator+=(mint o) {
    if ((v += o.v) >= P)
      v -= P;
    return *this;
  }
  mint &operator*=(mint o) {
    v = 1LL * v * o.v % P;
    return *this;
  }
  friend mint operator+(mint a, mint b) { return a += b; }
  friend mint operator*(mint a, mint b) { return a *= b; }
  mint pow(long long e) const {
    mint r = 1, b = *this;
    for (; e; e >>= 1, b *= b)
      if (e & 1)
        r *= b;
    return r;
  }
  mint inv() const { return pow(P - 2); }
};
void ntt(vector<mint> &a, bool inv) {
  int n = a.size();
  for (int i = 1, j = 0; i < n; ++i) {
    int b = n >> 1;
    for (; j & b; b >>= 1)
      j ^= b;
    j ^= b;
    if (i < j)
      swap(a[i], a[j]);
  }
  for (int len = 2; len <= n; len <<= 1) {
    mint w = mint(3).pow((P - 1) / len);
    if (inv)
      w = w.inv();
    for (int i = 0; i < n; i += len) {
      mint x = 1;
      for (int k = 0; k < len / 2; ++k) {
        mint u = a[i + k], t = a[i + k + len / 2] * x;
        a[i + k] = u + t;
        a[i + k + len / 2] = u + mint(P - t.v);
        x *= w;
      }
    }
  }
  if (inv) {
    mint d = mint(n).inv();
    for (auto &x : a)
      x *= d;
  }
}
int main() {
  print(1, "two", 3.5, 'c');
  print(vector<pair<int, string>>{{1, "a"}, {2, "b"}});
  print(str((u128)1 << 100), __lg(1000), __gcd(84, 36), __builtin_clzll(1),
        __builtin_ctz(8));
  vector<mint> a(8), b(8);
  for (int i = 0; i < 4; ++i)
    a[i] = i + 1, b[i] = 2 * i;
  ntt(a, false);
  ntt(b, false);
  for (int i = 0; i < 8; ++i)
    a[i] *= b[i];
  ntt(a, true);
  for (auto x : a)
    cout << x.v << ' ';
  cout << endl;
  auto cmp = [](const auto &x, const auto &y) { return x.second > y.second; };
  priority_queue<pair<int, int>, vector<pair<int, int>>, decltype(cmp)> q(cmp);
  q.emplace(1, 5);
  q.emplace(2, 3);
  print(q.top());
  array<array<int, 3>, 2> m{{{1, 2, 3}, {4, 5, 6}}};
  int s = 0;
  for (auto &[x, y, z] : m)
    s += x * y * z;
  print(s);
  auto start = chrono::steady_clock::now();
  mt19937_64 rng(chrono::steady_clock::now().time_since_epoch().count());
  vector<int> p(10);
  iota(p.begin(), p.end(), 0);
  shuffle(p.begin(), p.end(), rng);
  sort(p.begin(), p.end());
  print(p, (chrono::steady_clock::now() - start).count() > 0);
  char buf[20];
  scanf("%19s", buf);
  int k;
  cin >> k;
  assert(!cin);
  fprintf(stderr, "dbg\n");
}
