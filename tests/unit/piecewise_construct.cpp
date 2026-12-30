// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <string>
#include <tuple>
#include <unordered_map>
struct P {
  int a;
  std::string b;
  P(int a, std::string b) : a(a), b(b) {}
  P(const P &) = delete;
  ~P() { printf("~%d ", a); }
};
int main() {
  std::pair<int, P> p(std::piecewise_construct, std::forward_as_tuple(1),
                      std::forward_as_tuple(2, "x"));
  printf("%d %d %s\n", p.first, p.second.a, p.second.b.c_str());
  std::map<std::string, P> m;
  m.emplace(std::piecewise_construct, std::forward_as_tuple("k"),
            std::forward_as_tuple(3, "y"));
  m.try_emplace("z", 4, "zz");
  m.try_emplace("z", 5, "zz");
  for (auto &[k, v] : m)
    printf("%s %d ", k.c_str(), v.a);
  printf("\n");
  std::pair<std::string, int> q(std::piecewise_construct,
                                std::make_tuple(3, 'c'), std::make_tuple(9));
  printf("%s %d\n", q.first.c_str(), q.second);
  std::unordered_map<int, P> u;
  u.try_emplace(1, 7, "a");
  printf("%d\n", u.at(1).a);
}
