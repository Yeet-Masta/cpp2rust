// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pairs whose first member is const, and maps with keys of the program.
#include <algorithm>
#include <cstdio>
#include <map>
#include <memory>
#include <string>
#include <tuple>
#include <unordered_map>
#include <utility>
#include <vector>
struct K {
  static int copies, moves;
  int k;
  K(int k) : k(k) {}
  K(const K &o) : k(o.k) { ++copies; }
  K(K &&o) noexcept : k(o.k) {
    o.k = -1;
    ++moves;
  }
  K &operator=(const K &o) {
    k = o.k;
    ++copies;
    return *this;
  }
  K &operator=(K &&o) noexcept {
    k = o.k;
    o.k = -2;
    ++moves;
    return *this;
  }
  bool operator==(const K &o) const { return k == o.k; }
  bool operator<(const K &o) const { return k < o.k; }
};
int K::copies, K::moves;
struct H {
  std::size_t operator()(const K &k) const { return k.k; }
};
typedef std::pair<const K, std::unique_ptr<int>> Entry;
typedef std::pair<const K, std::string> Named;
static void report(const char *what) {
  printf("%s: %d copies %d moves\n", what, K::copies, K::moves);
  K::copies = K::moves = 0;
}
int main() {
  Entry a(K(1), std::unique_ptr<int>(new int(4)));
  report("make");
  Entry b(std::move(a));
  printf("%d %d %d\n", a.first.k, b.first.k, *b.second);
  report("move");
  std::map<K, std::unique_ptr<int>> m;
  m[K(3)] = std::unique_ptr<int>(new int(5));
  report("index");
  m.emplace(4, std::unique_ptr<int>(new int(6)));
  m.insert(std::move(b));
  m.insert(std::make_pair(K(9), std::unique_ptr<int>()));
  report("insert");
  std::pair<K, std::unique_ptr<int>> c(std::move(*m.begin()));
  printf("%d %d %zu\n", c.first.k, *c.second, m.size());
  report("convert");
  std::map<K, std::string> names{{K(1), "one"}, {K(2), "two"}};
  K::copies = K::moves = 0;
  std::pair<K, std::string> d = *names.begin();
  Named e = d;
  Named f = std::move(d);
  const Named g = f;
  Named h = std::move(g);
  printf("%d %s %d %s %d\n", d.first.k, e.second.c_str(), f.first.k,
         h.second.c_str(), g.first.k);
  report("names");
  std::vector<std::pair<K, std::string>> v(names.begin(), names.end());
  std::sort(v.begin(), v.end(),
            [](const auto &x, const auto &y) { return y.first < x.first; });
  printf("%d %s\n", v[0].first.k, v[0].second.c_str());
  std::tuple<const K, std::unique_ptr<int>> t(K(5),
                                              std::unique_ptr<int>(new int(7)));
  K::copies = K::moves = 0;
  auto u = std::move(t);
  printf("%d %d %d\n", std::get<0>(u).k, *std::get<1>(u), std::get<0>(t).k);
  report("tuple");
  std::unordered_map<K, std::unique_ptr<int>, H> n;
  n[1] = std::unique_ptr<int>(new int(1));
  auto node = n.extract(1);
  node.key().k = 2;
  n.insert(std::move(node));
  printf("%d\n", *n[2]);
}
