// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The number of elements has the same type as an element.

#include <cstdint>
#include <cstdio>
#include <vector>
int main() {
  std::vector<uint64_t> v(3, 5);
  size_t n = 2;
  std::vector<uint64_t> w(n, n);
  std::vector<unsigned long> x(n);
  w.insert(w.begin(), n, n);
  w.assign(n, n + 1);
  std::vector<int> y(3, 5);
  std::printf("%zu %zu %zu %zu\n", v.size(), w.size(), w[0],
              x.size() + y.size());
}
