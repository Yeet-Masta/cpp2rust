// ADDITIONAL_COMPILE_FLAGS: -std=c++20
#include <cstdio>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>
struct P {
  int x, y;
  bool operator==(const P &o) const { return x == o.x && y == o.y; }
};
struct PH {
  size_t operator()(const P &p) const { return p.x * 31 + p.y; }
};
int main() {
  std::unordered_map<int, int> u;
  u[4] = 5;
  u[1] = 2;
  ++u[4];
  for (int i = 0; i < 60; i++)
    u[i * 7] += i;
  for (auto &[k, v] : u)
    printf("%d:%d ", k, v);
  printf("%zu %zu\n", u.size(), u.bucket_count());
  for (int i = 0; i < 60; i += 2)
    u.erase(i * 7);
  for (auto &p : u)
    printf("%d ", p.first);
  printf("%zu\n", u.count(7));
  auto it = u.find(21);
  if (it != u.end())
    printf("%d\n", it->second);
  std::unordered_map<std::string, int> w;
  const char *t[] = {"the", "cat", "the", "dog", "a", "cat", "the"};
  for (auto s : t)
    w[s]++;
  for (const auto &p : w)
    printf("%s=%d ", p.first.c_str(), p.second);
  printf("%d\n", w.at("the"));
  std::unordered_set<int> s{5, 1, 5, 9, 30};
  s.insert(12);
  for (int x : s)
    printf("%d ", x);
  printf("%d%d\n", (int)s.contains(9), (int)s.contains(2));
  std::unordered_multiset<int> ms{3, 1, 3, 2, 3};
  for (int i = 0; i < 20; i++)
    ms.insert(i % 6);
  for (int x : ms)
    printf("%d ", x);
  printf("%zu\n", ms.erase(3));
  for (int x : ms)
    printf("%d ", x);
  printf("\n");
  std::unordered_map<P, std::string, PH> pm;
  pm[{1, 2}] = "a";
  pm.emplace(P{3, 4}, "b");
  printf("%s %zu\n", pm[P{3, 4}].c_str(), pm.size());
  std::unordered_multimap<std::string, int> mm;
  mm.insert({"k", 1});
  mm.insert({"j", 2});
  mm.emplace("k", 3);
  auto r = mm.equal_range("k");
  for (auto i = r.first; i != r.second; ++i)
    printf("%d ", i->second);
  printf("\n");
  auto u2 = u;
  printf("%d ", (int)(u2 == u));
  u2[1000] = 1;
  printf("%d\n", (int)(u2 == u));
  auto res = u2.try_emplace(1000, 4);
  printf("%d %d\n", (int)res.second, res.first->second);
  u2.insert_or_assign(1000, 9);
  printf("%d\n", u2.at(1000));
  u2.reserve(500);
  for (auto &p : u2)
    printf("%d ", p.first);
  printf("\n");
  u = std::move(u2);
  printf("%zu %zu\n", u.size(), u2.size());
  std::unordered_set<std::string> vis;
  for (int i = 0; i < 30; i++)
    vis.insert(std::to_string(i * i));
  for (auto &x : vis)
    printf("%s ", x.c_str());
  printf("\n");
  std::unordered_set<double> ds{1.5, 2.5, 0.0};
  for (double d : ds)
    printf("%g ", d);
  printf("\n");
  return 0;
}
