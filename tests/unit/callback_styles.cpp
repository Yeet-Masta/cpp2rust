// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions that are passed to the standard library.
#include <algorithm>
#include <cstdio>
#include <deque>
#include <functional>
#include <list>
#include <map>
#include <memory>
#include <optional>
#include <queue>
#include <ranges>
#include <set>
#include <string>
#include <string_view>
#include <unordered_map>
#include <variant>
#include <vector>
struct Person {
  std::string name;
  int age;
};
struct ByAge {
  bool operator()(const Person &a, const Person &b) const {
    return a.age < b.age;
  }
};
struct Hash {
  using is_transparent = void;
  size_t operator()(std::string_view s) const {
    return std::hash<std::string_view>()(s);
  }
};
int main() {
  std::vector<std::unique_ptr<Person>> v;
  v.push_back(std::make_unique<Person>(Person{"zoe", 30}));
  v.push_back(std::make_unique<Person>(Person{"al", 20}));
  std::sort(v.begin(), v.end(),
            [](const auto &a, const auto &b) { return a->age < b->age; });
  printf("%s\n", v[0]->name.c_str());
  std::ranges::sort(v, std::greater<>(),
                    [](const std::unique_ptr<Person> &p) { return p->age; });
  printf("%s\n", v[0]->name.c_str());
  std::ranges::sort(v, {},
                    [](const auto &p) -> std::string_view { return p->name; });
  printf("%s\n", v[0]->name.c_str());
  std::priority_queue<Person, std::vector<Person>, ByAge> q;
  q.push({"a", 1});
  q.push({"b", 5});
  q.push({"c", 3});
  printf("%s\n", q.top().name.c_str());
  std::list<std::string> l{"bb", "a", "ccc"};
  l.sort([](std::string_view a, std::string_view b) {
    return a.size() < b.size();
  });
  printf("%s\n", l.front().c_str());
  l.remove_if([](std::string_view s) { return s == "a"; });
  printf("%zu\n", l.size());
  std::deque<const char *> d{"q", "p"};
  std::sort(d.begin(), d.end(),
            [](std::string_view a, std::string_view b) { return a < b; });
  printf("%s\n", d[0]);
  std::unordered_map<std::string, int, Hash, std::equal_to<>> um{{"x", 1}};
  printf("%d\n", um.find(std::string_view("x"))->second);
  std::map<std::string, std::function<int(int)>> ops{
      {"inc", [](long x) { return x + 1; }}, {"neg", std::negate<int>()}};
  printf("%d %d\n", ops["inc"](1), ops.at("neg")(2));
  auto byLen = [](std::string_view s) { return s.size(); };
  std::vector<std::string> w{"one", "three", "four"};
  for (size_t n : w | std::views::transform(byLen))
    printf("%zu ", n);
  puts("");
  printf("%s\n", std::ranges::max_element(w, {}, byLen)->c_str());
}
