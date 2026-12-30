// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <memory>
int main() {
  std::map<int, std::unique_ptr<int>> m;
  m.emplace(1, new int(4));
  m[2] = std::make_unique<int>(3);
  printf("%d\n", *m.at(1));
  for (auto &[k, v] : m)
    printf("%d %d\n", k, *v);
  auto n = std::move(m);
  printf("%zu\n", n.size());
}
