// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Containers of function pointers.

#include <algorithm>
#include <cstdio>
#include <map>
#include <string>
#include <vector>
using Op = int (*)(int, int);
int add(int a, int b) { return a + b; }
int mul(int a, int b) { return a * b; }
struct E {
  const char *n;
  Op f;
};
int main() {
  std::vector<Op> v;
  v.push_back(add);
  v.push_back(&mul);
  v.emplace_back([](int a, int b) { return a - b; });
  v.insert(v.begin(), mul);
  for (auto f : v)
    std::printf("%d ", f(6, 3));
  std::puts("");
  std::vector<Op> w = v;
  w.resize(6);
  std::printf("%d %d\n", w[5] == nullptr, w[1] == add);
  std::map<std::string, Op> m{{"add", add}, {"mul", mul}};
  m["x"] = add;
  for (auto &[k, f] : m)
    std::printf("%s %d\n", k.c_str(), f(2, 5));
  std::vector<E> es{{"a", add}, {"m", mul}};
  es.push_back({"z", nullptr});
  for (auto &e : es)
    if (e.f)
      std::printf("%s%d ", e.n, e.f(1, 1));
  std::puts("");
  std::printf("%td\n", std::count(v.begin(), v.end(), &mul));
  std::swap(v[0], v[1]);
  v.erase(v.begin());
  std::printf("%zu %d\n", v.size(), v[0](7, 7));
  std::pair<Op, int> p{add, 3};
  std::printf("%d\n", p.first(p.second, 1));
  v.assign(2, add);
  v.clear();
  std::printf("%d\n", v.empty());
  return 0;
}
