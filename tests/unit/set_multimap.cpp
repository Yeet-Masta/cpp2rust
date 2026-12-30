#include <cstdio>
#include <map>
#include <set>
#include <string>
#include <vector>
struct P {
  int x, y;
  bool operator<(const P &o) const { return x != o.x ? x < o.x : y < o.y; }
};
struct Rev {
  bool operator()(int a, int b) const { return a > b; }
};
template <class C> void pr(const C &c) {
  for (const auto &x : c)
    printf("%d ", x);
  printf("(%zu)\n", c.size());
}
int main() {
  std::set<int> s{3, 1, 2};
  auto r = s.insert(2);
  printf("%d %d\n", *r.first, (int)r.second);
  for (int i = 0; i < 200; i++)
    s.insert((i * 37) % 101);
  for (int i = 0; i < 200; i += 3)
    s.erase((i * 31) % 101);
  pr(s);
  auto it = s.find(50);
  if (it != s.end())
    printf("found %d\n", *it);
  it = s.lower_bound(60);
  printf("%d ", *it);
  --it;
  printf("%d ", *it);
  it = s.end();
  --it;
  printf("%d\n", *it);
  for (auto i = s.rbegin(); i != s.rend(); ++i)
    printf("%d ", *i);
  printf("\n");
  std::set<int> t = s;
  t.erase(t.begin());
  printf("%d %d %d\n", (int)(t == s), (int)(s < t), (int)(t != s));
  t = std::move(s);
  printf("%zu %zu\n", t.size(), s.size());
  s = {5, 6};
  std::swap(s, t);
  pr(t);
  std::set<std::string> n;
  n.insert("b");
  n.emplace("a");
  n.insert(std::string("c"));
  for (auto &x : n)
    printf("%s ", x.c_str());
  printf("%zu\n", n.count("a"));
  std::set<P> ps;
  ps.insert({2, 1});
  ps.insert({1, 5});
  ps.insert({1, 2});
  for (auto &p : ps)
    printf("(%d,%d)", p.x, p.y);
  printf("\n");
  std::set<int, Rev> d{1, 5, 3};
  pr(d);
  std::multiset<int> m{4, 1, 4, 2};
  m.insert(4);
  pr(m);
  auto e = m.equal_range(4);
  int c = 0;
  for (auto i = e.first; i != e.second; ++i)
    c++;
  printf("%d %zu\n", c, m.erase(4));
  pr(m);
  std::multimap<int, std::string> mm;
  mm.insert({1, "x"});
  mm.insert(std::make_pair(0, "y"));
  mm.emplace(1, "z");
  for (auto &[k, v] : mm)
    printf("%d=%s ", k, v.c_str());
  printf("\n");
  mm.begin()->second = "w";
  printf("%s\n", mm.find(0)->second.c_str());
  std::vector<int> v{9, 8, 9};
  std::set<int> fv(v.begin(), v.end());
  pr(fv);
  std::vector<int> back(fv.begin(), fv.end());
  printf("%zu\n", back.size());
  return 0;
}
