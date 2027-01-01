// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Iterators of the buckets of the unordered containers.
#include <cstdio>
#include <stdexcept>
#include <unordered_set>

static void buckets() {
  std::unordered_set<int> u{1, 2, 3};
  size_t n = 0;
  for (size_t b = 0; b < u.bucket_count(); ++b)
    for (std::unordered_set<int>::local_iterator i = u.begin(b); i != u.end(b);
         ++i)
      n += *i;
  printf("%zu %zu %d\n", n, u.bucket_size(u.bucket(1)),
         u.max_load_factor() == 1.0f);
  swap(u, u);
}

int main() { buckets(); }
