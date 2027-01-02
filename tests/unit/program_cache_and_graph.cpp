// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Containers of classes of the program: a cache, a graph, an interval map.
// LRU cache, interval map, priority scheduling, graph algorithms, move-only
// values.
#include <algorithm>
#include <chrono>
#include <cstdio>
#include <deque>
#include <functional>
#include <list>
#include <map>
#include <memory>
#include <numeric>
#include <optional>
#include <queue>
#include <set>
#include <stdexcept>
#include <string>
#include <tuple>
#include <unordered_map>
#include <unordered_set>
#include <vector>
struct Point {
  int x = 0, y = 0;
  friend bool operator==(const Point &a, const Point &b) {
    return a.x == b.x && a.y == b.y;
  }
  friend bool operator<(const Point &a, const Point &b) {
    return std::tie(a.x, a.y) < std::tie(b.x, b.y);
  }
};
namespace std {
template <> struct hash<Point> {
  size_t operator()(const Point &p) const noexcept {
    return hash<int>()(p.x) * 31 + hash<int>()(p.y);
  }
};
} // namespace std
template <class K, class V, class Hash = std::hash<K>> class LruCache {
  using Item = std::pair<K, V>;
  std::list<Item> items_;
  std::unordered_map<K, typename std::list<Item>::iterator, Hash> index_;
  std::size_t capacity_;
  std::function<void(const K &, V &&)> evict_;

public:
  LruCache(std::size_t capacity, std::function<void(const K &, V &&)> evict)
      : capacity_(capacity), evict_(std::move(evict)) {}
  V *get(const K &key) {
    auto it = index_.find(key);
    if (it == index_.end())
      return nullptr;
    items_.splice(items_.begin(), items_, it->second);
    return &it->second->second;
  }
  void put(K key, V value) {
    if (auto *v = get(key)) {
      *v = std::move(value);
      return;
    }
    if (items_.size() == capacity_) {
      auto &last = items_.back();
      index_.erase(last.first);
      evict_(last.first, std::move(last.second));
      items_.pop_back();
    }
    items_.emplace_front(std::move(key), std::move(value));
    index_[items_.front().first] = items_.begin();
  }
};
struct Event {
  double when;
  int id;
  std::unique_ptr<std::string> payload;
  bool operator>(const Event &o) const {
    return when > o.when || (when == o.when && id > o.id);
  }
};
template <class K, class V> class IntervalMap {
  std::map<K, V> map_;
  V initial_;

public:
  explicit IntervalMap(V v) : initial_(std::move(v)) {}
  void assign(K from, K to, const V &value) {
    if (!(from < to))
      return;
    V after = (*this)[to];
    auto lo = map_.lower_bound(from), hi = map_.upper_bound(to);
    map_.erase(lo, hi);
    map_.insert_or_assign(std::move(from), value);
    map_.insert_or_assign(std::move(to), std::move(after));
  }
  const V &operator[](const K &k) const {
    auto it = map_.upper_bound(k);
    return it == map_.begin() ? initial_ : std::prev(it)->second;
  }
  std::size_t size() const { return map_.size(); }
};
class Graph {
  std::unordered_map<std::string, std::vector<std::pair<std::string, int>>>
      edges_;

public:
  void edge(const std::string &a, const std::string &b, int w) {
    edges_[a].emplace_back(b, w);
    edges_[b].emplace_back(a, w);
  }
  std::optional<std::pair<int, std::vector<std::string>>>
  path(const std::string &from, const std::string &to) const {
    using Entry = std::tuple<int, std::string, std::string>;
    std::priority_queue<Entry, std::vector<Entry>, std::greater<Entry>> queue;
    std::map<std::string, std::pair<int, std::string>> best;
    queue.emplace(0, from, "");
    while (!queue.empty()) {
      auto [d, node, prev] = queue.top();
      queue.pop();
      if (!best.try_emplace(node, d, prev).second)
        continue;
      if (node == to) {
        std::vector<std::string> nodes;
        for (std::string n = to; !n.empty(); n = best.at(n).second)
          nodes.push_back(n);
        std::reverse(nodes.begin(), nodes.end());
        return std::pair(d, std::move(nodes));
      }
      if (auto it = edges_.find(node); it != edges_.end())
        for (const auto &[next, w] : it->second)
          if (!best.count(next))
            queue.emplace(d + w, next, node);
    }
    return std::nullopt;
  }
};
int main() {
  LruCache<Point, std::unique_ptr<std::string>> cache(
      2, [](const Point &p, std::unique_ptr<std::string> &&v) {
        printf("evict %d,%d %s\n", p.x, p.y, v ? v->c_str() : "-");
      });
  cache.put({1, 1}, std::make_unique<std::string>("a"));
  cache.put({2, 2}, std::make_unique<std::string>("b"));
  cache.get({1, 1});
  cache.put({3, 3}, nullptr);
  cache.put({4, 4}, std::make_unique<std::string>("d"));
  cache.put({3, 3}, std::make_unique<std::string>("c"));
  printf("%s %d\n", (*cache.get({3, 3}))->c_str(),
         cache.get({1, 1}) == nullptr);
  std::priority_queue<Event, std::vector<Event>, std::greater<>> events;
  for (int i = 0; i < 5; ++i)
    events.push(
        Event{(i * 7 % 5) / 2.0, i, std::make_unique<std::string>(i, '*')});
  while (!events.empty()) {
    Event e = std::move(const_cast<Event &>(events.top()));
    events.pop();
    printf("%.1f %d %s\n", e.when, e.id, e.payload->c_str());
  }
  IntervalMap<int, char> im('-');
  im.assign(2, 8, 'a');
  im.assign(4, 6, 'b');
  im.assign(7, 12, 'c');
  for (int i = 0; i < 14; ++i)
    putchar(im[i]);
  printf(" %zu\n", im.size());
  Graph g;
  g.edge("a", "b", 4);
  g.edge("a", "c", 1);
  g.edge("c", "b", 2);
  g.edge("b", "d", 5);
  if (auto p = g.path("a", "d")) {
    printf("%d:", p->first);
    for (auto &n : p->second)
      printf(" %s", n.c_str());
  }
  printf(" %d\n", g.path("a", "z").has_value());
  std::set<Point> points{{3, 1}, {1, 2}, {1, 1}};
  std::unordered_set<Point> seen(points.begin(), points.end());
  seen.insert({1, 2});
  std::map<Point, std::set<std::string>> tags;
  tags[{1, 2}].insert("x");
  tags[{1, 2}].insert("w");
  auto moved = std::move(tags);
  auto node = moved.extract(Point{1, 2});
  node.key() = {9, 9};
  moved.insert(std::move(node));
  printf("%zu %d %zu %s\n", seen.size(), points.begin()->y, tags.size(),
         moved[{9, 9}].begin()->c_str());
  std::vector<std::vector<std::unique_ptr<int>>> grid(2);
  for (auto &row : grid)
    for (int i = 0; i < 3; ++i)
      row.push_back(std::make_unique<int>(i));
  std::rotate(grid[0].begin(), grid[0].begin() + 1, grid[0].end());
  grid.insert(grid.begin(), std::move(grid[1]));
  int s = 0;
  for (auto &row : grid)
    for (auto &p : row)
      s = s * 10 + *p;
  printf("%d %zu\n", s, grid.size());
  std::deque<std::pair<std::string, std::optional<Point>>> dq;
  dq.emplace_back("a", Point{1, 2});
  dq.emplace_front("b", std::nullopt);
  dq.push_back({"c", {}});
  std::stable_partition(dq.begin(), dq.end(),
                        [](const auto &e) { return e.second.has_value(); });
  for (auto &[n, p] : dq)
    printf("%s%d ", n.c_str(), p.value_or(Point{5, 5}).x);
  printf("\n");
}
