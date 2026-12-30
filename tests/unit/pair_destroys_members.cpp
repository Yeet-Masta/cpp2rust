// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <memory>
#include <utility>
#include <vector>
struct T {
  int v;
  T(int v = 0) : v(v) { printf("T%d ", v); }
  T(const T &o) : v(o.v) { printf("c%d ", v); }
  ~T() { printf("~%d ", v); }
};
int main() {
  {
    std::pair<int, T> p(1, 2);
    printf("| ");
    std::pair<T, T> q(p.second, 4);
    printf("| ");
    auto r = std::make_pair(1, T(5));
    printf("| ");
  }
  printf("\n");
  {
    std::pair<int, std::shared_ptr<T>> p{1, std::make_shared<T>(3)};
  }
  printf("\n");
  {
    std::vector<std::pair<int, T>> v;
    v.reserve(3);
    v.emplace_back(1, 9);
    v.push_back({2, 8});
    printf("| ");
  }
  printf("\n");
}
