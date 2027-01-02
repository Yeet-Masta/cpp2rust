// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The trees, hash tables and heaps of __gnu_pbds.

#include <cstdio>
#include <ext/pb_ds/assoc_container.hpp>
#include <ext/pb_ds/priority_queue.hpp>
#include <ext/pb_ds/tree_policy.hpp>
#include <map>
#include <set>
#include <string>
template <class K, class V = __gnu_pbds::null_type, class C = std::less<K>>
using Tree = __gnu_pbds::tree<K, V, C, __gnu_pbds::rb_tree_tag,
                              __gnu_pbds::tree_order_statistics_node_update>;
int main() {
  Tree<int> t;
  std::set<int> s;
  unsigned x = 12345;
  auto rnd = [&] { return x = x * 1103515245 + 12345, (x >> 16) % 500; };
  bool same = true;
  for (int i = 0; i < 5000; ++i) {
    int v = rnd();
    if (rnd() % 3)
      same &= t.insert(v).second == s.insert(v).second;
    else
      same &= t.erase(v) == (s.erase(v) != 0);
    same &=
        t.size() == s.size() &&
        t.order_of_key(v) == (size_t)std::distance(s.begin(), s.lower_bound(v));
    if (!s.empty()) {
      size_t k = rnd() % s.size();
      same &= *t.find_by_order(k) == *std::next(s.begin(), k);
    }
    auto lb = t.lower_bound(v);
    auto sl = s.lower_bound(v);
    same &= (lb == t.end()) == (sl == s.end()) && (sl == s.end() || *lb == *sl);
  }
  auto si = s.begin();
  for (int v : t)
    same &= v == *si++;
  auto ri = s.rbegin();
  for (auto it = t.rbegin(); it != t.rend(); ++it)
    same &= *it == *ri++;
  printf("%d %zu %d\n", same, t.size(), t.find_by_order(t.size()) == t.end());
  Tree<std::string, int, std::greater<std::string>> m;
  m["a"] = 1;
  m["b"] += 2;
  m["c"];
  m["b"]++;
  for (auto &p : m)
    printf("%s=%d ", p.first.c_str(), p.second);
  printf("%zu %d\n", m.order_of_key("b"), m.find("zz") == m.end());
  auto copy = m;
  copy["d"] = 4;
  m.swap(copy);
  printf("%zu %zu %s\n", m.size(), copy.size(), m.begin()->first.c_str());
  Tree<std::pair<int, int>> ms;
  ms.insert({3, 0});
  ms.insert({3, 1});
  ms.insert({1, 2});
  printf("%zu\n", ms.order_of_key({3, 1}));
  Tree<int> lo, hi;
  for (int i = 0; i < 10; ++i)
    lo.insert(i);
  lo.split(6, hi);
  printf("%zu %zu %d\n", lo.size(), hi.size(), *hi.begin());
  lo.join(hi);
  printf("%zu %zu\n", lo.size(), hi.size());
  __gnu_pbds::priority_queue<int> q, r;
  auto it = q.push(5);
  q.push(9);
  q.push(7);
  r.push(20);
  q.modify(it, 30);
  printf("%d\n", q.top());
  q.erase(it);
  q.join(r);
  int sum = 0;
  for (int v : q)
    sum += v;
  printf("%zu %zu %d ", q.size(), r.size(), sum);
  while (!q.empty()) {
    printf("%d ", q.top());
    q.pop();
  }
  printf("\n");
  __gnu_pbds::priority_queue<std::pair<long, int>,
                             std::greater<std::pair<long, int>>,
                             __gnu_pbds::pairing_heap_tag>
      h;
  for (int i = 0; i < 300; ++i)
    h.push({rnd(), i});
  long last = -1;
  bool ok = true;
  while (!h.empty()) {
    ok &= h.top().first >= last;
    last = h.top().first;
    h.pop();
  }
  printf("%d\n", ok);
  __gnu_pbds::gp_hash_table<int, int> g;
  __gnu_pbds::cc_hash_table<std::string, int> c;
  for (int i = 0; i < 100; ++i)
    g[i % 17] += i;
  c["x"] = 3;
  printf("%zu %d %d %d %zu\n", g.size(), g[3], g.find(99) == g.end(), c["x"],
         c.size());
  g.erase(3);
  int tot = 0;
  for (auto &p : g)
    tot += p.second;
  printf("%d\n", tot);
  __gnu_pbds::gp_hash_table<int, __gnu_pbds::null_type> hs;
  hs.insert(4);
  hs.insert(4);
  printf("%zu\n", hs.size());
}
