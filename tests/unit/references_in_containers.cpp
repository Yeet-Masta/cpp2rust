// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References in pairs, tuples and wrappers.
#include <algorithm>
#include <cstdio>
#include <functional>
#include <map>
#include <string>
#include <tuple>
#include <unordered_map>
#include <utility>
#include <vector>
// references in pairs, tuples and wrappers
struct Rec {
  std::string name;
  int score;
  double w;
  auto key() const { return std::tie(score, name); }
};
std::pair<const std::string &, int &> view(Rec &r) { return {r.name, r.score}; }
std::tuple<std::string &, int &> edit(Rec &r) {
  return std::tie(r.name, r.score);
}
int main() {
  std::vector<Rec> v{{"ann", 3, .5}, {"bob", 9, 1.5}, {"cy", 3, 2.5}};
  std::sort(v.begin(), v.end(), [](const Rec &a, const Rec &b) {
    return std::make_tuple(-a.score, std::cref(a.name)) <
           std::make_tuple(-b.score, std::cref(b.name));
  });
  for (auto &r : v) {
    auto [n, s] = view(r);
    s += n.size();
    printf("%s:%d ", r.name.c_str(), r.score);
  }
  printf("\n");
  std::vector<std::reference_wrapper<Rec>> by(v.begin(), v.end());
  std::sort(by.begin(), by.end(),
            [](const Rec &a, const Rec &b) { return a.key() < b.key(); });
  for (Rec &r : by) {
    r.w *= 2;
    printf("%s ", r.name.c_str());
  }
  printf("%g\n", v[0].w);
  edit(v[1]) = std::make_tuple("dan", 77);
  printf("%s %d\n", v[1].name.c_str(), v[1].score);
  std::map<std::string, std::reference_wrapper<int>> idx;
  for (auto &r : v)
    idx.emplace(r.name, std::ref(r.score));
  idx.at("dan").get()++;
  printf("%d\n", v[1].score);
  int a = 1, b = 2, c = 3;
  std::tie(a, b, c) = std::make_tuple(c, a, b);
  printf("%d%d%d\n", a, b, c);
  std::vector<std::pair<std::string &, int>> refs;
  refs.emplace_back(v[0].name, 1);
  refs.push_back({v[2].name, 2});
  for (auto &[n, i] : refs)
    n += std::to_string(i);
  printf("%s %s\n", v[0].name.c_str(), v[2].name.c_str());
  std::unordered_map<int, std::pair<Rec *, int>> um;
  um[4] = {&v[0], 4};
  auto &[ptr, k] = um[4];
  ptr->score = k;
  printf("%d\n", v[0].score);
  auto add = [](int &x, int y) -> int & { return x += y; };
  std::apply(add, std::pair<int &, int>(a, 10)) *= 2;
  printf("%d\n", a);
}
