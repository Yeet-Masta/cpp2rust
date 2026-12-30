#include <algorithm>
#include <cstdio>
#include <functional>
#include <iterator>
#include <map>
#include <numeric>
#include <string>
#include <vector>
struct P {
  int a;
  std::string n;
  bool operator<(const P &o) const { return a < o.a; }
  bool operator==(const P &o) const { return a == o.a; }
};
template <class C> void pr(const char *t, const C &c) {
  printf("%s:", t);
  for (auto &x : c)
    printf(" %d", (int)x);
  printf("\n");
}
bool odd(int x) { return x % 2 != 0; }
int main() {
  std::vector<int> v{1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
  std::rotate(v.begin(), v.begin() + 3, v.end());
  pr("rot", v);
  auto m = std::partition(v.begin(), v.end(), odd);
  printf("%d\n", (int)(m - v.begin()));
  std::sort(v.begin(), v.end());
  std::stable_partition(v.begin(), v.end(), odd);
  pr("sp", v);
  std::make_heap(v.begin(), v.end());
  v.push_back(42);
  std::push_heap(v.begin(), v.end());
  printf("%d\n", v.front());
  std::pop_heap(v.begin(), v.end());
  printf("%d\n", v.back());
  v.pop_back();
  std::sort_heap(v.begin(), v.end());
  pr("heap", v);
  std::vector<int> a{1, 3, 5, 7}, b{3, 4, 5, 6}, o;
  std::set_union(a.begin(), a.end(), b.begin(), b.end(), std::back_inserter(o));
  pr("un", o);
  o.clear();
  std::set_intersection(a.begin(), a.end(), b.begin(), b.end(),
                        std::back_inserter(o));
  pr("in", o);
  o.clear();
  std::merge(a.begin(), a.end(), b.begin(), b.end(), std::back_inserter(o));
  pr("mg", o);
  o.clear();
  std::copy_if(v.begin(), v.end(), std::back_inserter(o),
               [](int x) { return x > 5; });
  pr("ci", o);
  int arr[] = {3, 1, 2};
  do {
    printf("%d%d%d ", arr[0], arr[1], arr[2]);
  } while (std::next_permutation(arr, arr + 3));
  printf("\n");
  std::vector<P> ps{{3, "c"}, {1, "a"}, {2, "b"}};
  std::sort(ps.begin(), ps.end(),
            [](const P &x, const P &y) { return x.n > y.n; });
  for (auto &p : ps)
    printf("%s", p.n.c_str());
  auto it =
      std::find_if(ps.begin(), ps.end(), [](const P &p) { return p.a == 2; });
  printf(" %s\n", it->n.c_str());
  std::partial_sort(ps.begin(), ps.begin() + 1, ps.end());
  printf("%s\n", ps[0].n.c_str());
  ps.erase(
      std::remove_if(ps.begin(), ps.end(), [](const P &p) { return p.a == 1; }),
      ps.end());
  printf("%zu\n", ps.size());
  std::string s = "hello";
  std::reverse(s.begin(), s.end());
  std::replace(s.begin(), s.end(), 'l', 'L');
  printf("%s %d\n", s.c_str(), (int)std::count(s.begin(), s.end(), 'L'));
  std::string j =
      std::accumulate(ps.begin(), ps.end(), std::string("x"),
                      [](std::string acc, const P &p) { return acc + p.n; });
  printf("%s\n", j.c_str());
  printf("%d %d %d\n", std::min({4, 2, 8}), std::max({4, 2, 8}),
         std::clamp(15, 0, 10));
  printf("%d %d\n", std::gcd(12, 18), std::lcm(4, 6));
  auto mm = std::minmax_element(a.begin(), a.end());
  printf("%d %d\n", *mm.first, *mm.second);
  printf("%d %d %d\n", std::inner_product(a.begin(), a.end(), b.begin(), 0),
         (int)std::equal(a.begin(), a.end(), b.begin()),
         (int)std::binary_search(a.begin(), a.end(), 5));
  auto er = std::equal_range(o.begin(), o.end(), 7);
  printf("%d\n", (int)std::distance(er.first, er.second));
  std::map<int, int> mp;
  mp[1] = 2;
  mp[5] = 6;
  auto mi = std::find_if(
      mp.begin(), mp.end(),
      [](const std::pair<const int, int> &p) { return p.second == 6; });
  printf("%d\n", mi->first);
  printf("%d\n", std::next(mp.begin())->second);
  std::vector<int> f(4);
  std::fill_n(f.begin(), 2, 9);
  int g = 0;
  std::generate(f.begin() + 2, f.end(), [&g] { return ++g; });
  pr("fg", f);
  std::partial_sum(f.begin(), f.end(), f.begin());
  pr("ps", f);
  printf("%d\n", (int)std::is_sorted(f.begin(), f.end()));
  std::nth_element(v.begin(), v.begin() + 2, v.end());
  printf("%d\n", v[2]);
  std::swap_ranges(a.begin(), a.end(), b.begin());
  pr("sr", a);
  printf("%d\n", (int)std::lexicographical_compare(a.begin(), a.end(),
                                                   b.begin(), b.end()));
  return 0;
}
