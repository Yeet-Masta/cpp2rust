// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <cassert>
#include <cmath>
#include <iostream>
#include <limits>
#include <map>
#include <memory>
#include <numeric>
#include <queue>
#include <set>
#include <sstream>
#include <string>
#include <tuple>
#include <unordered_map>
#include <unordered_set>
#include <variant>
#include <vector>
template <class W> class Graph {
public:
  struct Edge {
    int to;
    W w;
    bool operator<(const Edge &o) const {
      return std::tie(w, to) < std::tie(o.w, o.to);
    }
  };

private:
  std::vector<std::vector<Edge>> adj_;

public:
  explicit Graph(int n) : adj_(n) {}
  void add(int a, int b, W w) {
    adj_[a].push_back({b, w});
    adj_.at(b).emplace_back(Edge{a, w});
  }
  std::vector<W> dijkstra(int s) const {
    constexpr W inf = std::numeric_limits<W>::max();
    std::vector<W> d(adj_.size(), inf);
    using St = std::pair<W, int>;
    std::priority_queue<St, std::vector<St>, std::greater<St>> q;
    q.emplace(d[s] = 0, s);
    while (!q.empty()) {
      auto [c, u] = q.top();
      q.pop();
      if (c > d[u])
        continue;
      for (const auto &[v, w] : adj_[u])
        if (auto nc = c + w; nc < d[v])
          q.push({d[v] = nc, v});
    }
    return d;
  }
  W mst() const {
    std::set<std::tuple<W, int, int>> es;
    for (int i = 0; i < int(adj_.size()); ++i)
      for (auto &e : adj_[i])
        if (i < e.to)
          es.insert({e.w, i, e.to});
    std::vector<int> p(adj_.size());
    std::iota(p.begin(), p.end(), 0);
    auto find = [&](auto &&self, int x) -> int {
      return p[x] == x ? x : p[x] = self(self, p[x]);
    };
    W t{};
    for (auto [w, a, b] : es) {
      a = find(find, a);
      b = find(find, b);
      if (a != b) {
        p[a] = b;
        t += w;
      }
    }
    return t;
  }
};
struct Num {
  double v;
};
struct Add;
struct Mul;
struct Var {
  std::string n;
};
using Expr = std::variant<Num, Var, std::unique_ptr<Add>, std::unique_ptr<Mul>>;
struct Add {
  Expr l, r;
};
struct Mul {
  Expr l, r;
};
template <class... F> struct overloaded : F... {
  using F::operator()...;
};
template <class... F> overloaded(F...) -> overloaded<F...>;
double eval(const Expr &e, const std::map<std::string, double> &env) {
  return std::visit(overloaded{[](const Num &n) { return n.v; },
                               [&](const Var &v) { return env.at(v.n); },
                               [&](const std::unique_ptr<Add> &a) {
                                 return eval(a->l, env) + eval(a->r, env);
                               },
                               [&](const std::unique_ptr<Mul> &m) {
                                 return eval(m->l, env) * eval(m->r, env);
                               }},
                    e);
}
Expr diff(const Expr &e, const std::string &x);
Expr copy(const Expr &e) {
  if (auto n = std::get_if<Num>(&e))
    return *n;
  if (auto v = std::get_if<Var>(&e))
    return *v;
  if (auto a = std::get_if<std::unique_ptr<Add>>(&e))
    return std::make_unique<Add>(Add{copy((*a)->l), copy((*a)->r)});
  auto &m = std::get<std::unique_ptr<Mul>>(e);
  return std::make_unique<Mul>(Mul{copy(m->l), copy(m->r)});
}
Expr diff(const Expr &e, const std::string &x) {
  switch (e.index()) {
  case 0:
    return Num{0};
  case 1:
    return Num{std::get<1>(e).n == x ? 1. : 0.};
  case 2: {
    auto &a = *std::get<2>(e);
    return std::make_unique<Add>(Add{diff(a.l, x), diff(a.r, x)});
  }
  default: {
    auto &m = *std::get<3>(e);
    return std::make_unique<Add>(
        Add{std::make_unique<Mul>(Mul{diff(m.l, x), copy(m.r)}),
            std::make_unique<Mul>(Mul{copy(m.l), diff(m.r, x)})});
  }
  }
}
struct Pt {
  int x, y;
  bool operator==(const Pt &o) const { return x == o.x && y == o.y; }
};
namespace std {
template <> struct hash<Pt> {
  size_t operator()(const Pt &p) const noexcept {
    return hash<int>()(p.x) * 31 + hash<int>{}(p.y);
  }
};
} // namespace std
int life(std::unordered_set<Pt> cells, int gens) {
  while (gens--) {
    std::unordered_map<Pt, int> n;
    for (auto &c : cells)
      for (int dx = -1; dx <= 1; ++dx)
        for (int dy = -1; dy <= 1; ++dy)
          if (dx || dy)
            ++n[{c.x + dx, c.y + dy}];
    std::unordered_set<Pt> next;
    for (auto &[p, k] : n)
      if (k == 3 || (k == 2 && cells.count(p)))
        next.insert(p);
    cells = std::move(next);
  }
  int s = 0;
  for (auto &c : cells)
    s += c.x * 10 + c.y;
  return s;
}
template <class T, size_t R, size_t C> struct Mat {
  T a[R][C]{};
  constexpr T &operator()(size_t r, size_t c) { return a[r][c]; }
  constexpr const T &operator()(size_t r, size_t c) const { return a[r][c]; }
  template <size_t K>
  constexpr Mat<T, R, K> operator*(const Mat<T, C, K> &o) const {
    Mat<T, R, K> m;
    for (size_t i = 0; i < R; ++i)
      for (size_t j = 0; j < K; ++j)
        for (size_t k = 0; k < C; ++k)
          m(i, j) += a[i][k] * o(k, j);
    return m;
  }
  static constexpr Mat id() {
    static_assert(R == C);
    Mat m;
    for (size_t i = 0; i < R; ++i)
      m(i, i) = 1;
    return m;
  }
};
template <class M> constexpr M power(M b, unsigned n) {
  M r = M::id();
  for (; n; n >>= 1, b = b * b)
    if (n & 1)
      r = r * b;
  return r;
}
int main() {
  Graph<int> g(5);
  g.add(0, 1, 4);
  g.add(0, 2, 1);
  g.add(2, 1, 2);
  g.add(1, 3, 5);
  for (int d : g.dijkstra(0))
    std::cout << (d == std::numeric_limits<int>::max() ? -1 : d) << ' ';
  std::cout << g.mst() << '\n';
  Expr e = std::make_unique<Mul>(
      Mul{Var{"x"}, std::make_unique<Add>(Add{Var{"x"}, Num{3}})});
  std::cout << eval(e, {{"x", 2}}) << ' ' << eval(diff(e, "x"), {{"x", 2}})
            << '\n';
  try {
    eval(e, {});
  } catch (const std::out_of_range &) {
    std::cout << "unbound\n";
  }
  std::cout << life({{1, 0}, {2, 1}, {0, 2}, {1, 2}, {2, 2}}, 8) << '\n';
  constexpr auto fib = power(Mat<long, 2, 2>{{{1, 1}, {1, 0}}}, 50);
  static_assert(fib(0, 1) == 12586269025);
  std::cout << fib(0, 1) << '\n';
}
