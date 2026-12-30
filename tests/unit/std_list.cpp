#include <algorithm>
#include <cstdio>
#include <iterator>
#include <list>
#include <memory>
#include <string>
template <class L> void pr(const L &l) {
  for (const auto &x : l)
    printf("%d ", x);
  printf("(%zu)\n", l.size());
}
struct T {
  int v;
  T(int v) : v(v) { printf("+%d ", v); }
  T(const T &o) : v(o.v) { printf("c%d ", v); }
  T(T &&o) : v(o.v) {
    o.v = -1;
    printf("m%d ", v);
  }
  ~T() { printf("-%d ", v); }
};
int main() {
  std::list<int> l{5, 3, 9, 3};
  l.push_front(1);
  l.push_back(7);
  pr(l);
  l.sort();
  pr(l);
  l.reverse();
  pr(l);
  l.remove(3);
  pr(l);
  auto it = std::find(l.begin(), l.end(), 7);
  l.insert(it, 100);
  it = l.erase(it);
  printf("%d\n", *it);
  pr(l);
  std::list<int> m(3, 4);
  l.splice(std::next(l.begin()), m);
  pr(l);
  pr(m);
  l.unique();
  pr(l);
  m.assign({2, 1});
  l.sort([](int a, int b) { return a > b; });
  m.merge(l, std::greater<int>());
  pr(m);
  auto n = m;
  n.resize(2);
  printf("%d%d %d %d\n", (int)(n == m), (int)(n < m), n.front(), n.back());
  for (auto i = m.rbegin(); i != m.rend(); ++i)
    printf("%d ", *i);
  printf("\n");
  {
    std::list<T> t;
    t.emplace_back(1);
    t.push_back(T(2));
    t.push_front(T(3));
    t.pop_back();
    printf("\n");
  }
  printf("\n");
  std::list<std::string> s{"b", "a"};
  s.sort();
  for (auto &x : s)
    printf("%s ", x.c_str());
  std::list<std::unique_ptr<int>> u;
  u.push_back(std::make_unique<int>(5));
  printf("%d %d\n", *u.back(), (int)std::distance(s.begin(), s.end()));
  n = std::move(m);
  pr(n);
  pr(m);
  return 0;
}
