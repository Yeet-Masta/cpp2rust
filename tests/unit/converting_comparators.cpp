// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions whose parameters the elements are converted to.
#include <algorithm>
#include <cstdio>
#include <functional>
#include <map>
#include <numeric>
#include <string>
#include <string_view>
#include <vector>
struct Meters {
  double v;
};
struct Feet {
  double v;
  operator Meters() const { return {v * 0.3}; }
};
struct Key {
  int k;
  Key(int i) : k(i) {}
};
int main() {
  std::vector<std::string> s{"b", "aa", "c"};
  std::sort(s.begin(), s.end(), [](std::string_view a, std::string_view b) {
    return a.size() > b.size() || (a.size() == b.size() && a < b);
  });
  printf("%s %s\n", s[0].c_str(), s[1].c_str());
  std::vector<const char *> c{"b", "aa", "c"};
  std::sort(c.begin(), c.end(),
            [](const std::string &a, const std::string &b) { return a < b; });
  printf("%s %s\n", c[0], c[1]);
  std::vector<Feet> f{{3}, {1}, {2}};
  std::stable_sort(f.begin(), f.end(),
                   [](const Meters &a, const Meters &b) { return a.v < b.v; });
  printf("%g %g\n", f[0].v, f[1].v);
  std::sort(f.begin(), f.end(), [](Meters a, Meters b) { return a.v > b.v; });
  printf("%g %g\n", f[0].v, f[1].v);
  std::vector<int> v{3, 1, 2};
  std::sort(v.begin(), v.end(),
            [](const Key &a, const Key &b) { return a.k < b.k; });
  printf("%d %d\n", v[0], v[1]);
  printf("%d\n", (int)std::count_if(c.begin(), c.end(), [](std::string_view x) {
           return x.size() == 1;
         }));
  printf("%d\n", (int)(std::find_if(v.begin(), v.end(),
                                    [](Key x) { return x.k == 2; }) -
                       v.begin()));
  printf("%d\n",
         std::accumulate(v.begin(), v.end(), 0,
                         [](long a, const Key &b) { return (int)a + b.k; }));
  std::vector<std::string> t;
  std::transform(c.begin(), c.end(), std::back_inserter(t),
                 [](std::string x) { return x + "!"; });
  printf("%s\n", t[0].c_str());
  std::for_each(c.begin(), c.end(),
                [](const std::string &x) { printf("%s ", x.c_str()); });
  puts("");
  std::function<size_t(const char *)> g = [](const std::string &x) {
    return x.size();
  };
  printf("%zu\n", g("four"));
  auto lb =
      std::lower_bound(v.begin(), v.end(), 2,
                       [](const Key &a, const Key &b) { return a.k < b.k; });
  printf("%d\n", (int)(lb - v.begin()));
  std::equal(v.begin(), v.end(), f.begin(), [](const Key &a, Meters b) {
    printf("%d %g\n", a.k, b.v);
    return true;
  });
  s.erase(std::remove_if(s.begin(), s.end(),
                         [](std::string_view x) { return x == "b"; }),
          s.end());
  printf("%zu\n", s.size());
  printf("%s\n",
         std::min_element(c.begin(), c.end(), [](std::string a, std::string b) {
           return a < b;
         })[0]);
  struct Less {
    bool operator()(const std::string &a, const std::string &b) const {
      return b < a;
    }
  };
  std::sort(c.begin(), c.end(), Less());
  bool (*fp)(std::string_view, std::string_view) =
      [](std::string_view a, std::string_view b) { return a < b; };
  std::sort(s.begin(), s.end(), fp);
  std::function<bool(std::string, std::string)> fn = Less();
  std::sort(c.begin(), c.end(), fn);
  printf("%s %s\n", c[0], s[0].c_str());
  int raw[3] = {2, 3, 1};
  std::sort(raw, raw + 3, [](Key a, Key b) { return a.k > b.k; });
  printf("%d\n", raw[0]);
  std::map<std::string, int, std::less<>> m{{"k", 1}};
  printf("%d\n", (int)m.count(std::string_view("k")));
  printf("%s\n", std::max("x", "y",
                          [](std::string a, std::string b) { return a < b; }));
}
