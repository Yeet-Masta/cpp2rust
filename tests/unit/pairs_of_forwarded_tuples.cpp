// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Tuples of references to temporaries as arguments.

#include <cstdio>
#include <string>
#include <tuple>
#include <utility>
#include <vector>

int main() {
  std::vector<std::pair<std::string, std::vector<int>>> y;
  y.emplace_back(std::piecewise_construct, std::forward_as_tuple(2, 'z'),
                 std::forward_as_tuple(4));
  printf("%s %zu\n", y[0].first.c_str(), y[0].second.size());
}
