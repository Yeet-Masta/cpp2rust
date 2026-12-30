#include <algorithm>
#include <cstdio>
#include <deque>
#include <functional>
#include <numeric>
#include <string>
#include <vector>
template <class D> void pr(const D &d) {
  for (auto &x : d)
    printf("%d ", x);
  printf("(%zu)\n", d.size());
}
struct S {
  int v;
  int get(int k) const { return v + k; }
};
int main() {
  std::deque<int> d{3, 1, 2};
  int &r = d.front();
  for (int i = 0; i < 20; i++) {
    d.push_back(i);
    d.push_front(-i);
  }
  r = 99;
  pr(d);
  std::sort(d.begin(), d.end());
  pr(d);
  d.insert(d.begin() + 3, {7, 8, 9});
  d.erase(d.begin() + 10, d.begin() + 20);
  d.erase(d.begin() + 1);
  pr(d);
  printf("%d %d\n", d[4], std::accumulate(d.begin(), d.end(), 0));
  for (auto i = d.rbegin(); i != d.rend(); ++i)
    printf("%d ", *i);
  printf("\n");
  auto e = d;
  e.pop_front();
  printf("%d%d\n", (int)(e == d), (int)(e < d));
  std::vector<int> v(d.begin(), d.end());
  printf("%zu %d\n", v.size(), (int)(d.end() - d.begin()));
  e = std::move(d);
  std::reverse(e.begin(), e.end());
  pr(e);
  std::deque<std::string> s(3, "q");
  s.emplace_front("z");
  s.resize(5);
  for (auto &x : s)
    printf("[%s]", x.c_str());
  auto it = std::find(e.begin(), e.end(), 99);
  printf("%d\n", (int)(it - e.begin()));
  printf("%d\n", std::invoke([](int a) { return a * 2; }, 4));
  return 0;
}
