// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Containers that would be too large.
#include <cstdio>
#include <stdexcept>
#include <vector>

static void lengths() {
  struct T {
    int a;
  };
  try {
    std::vector<int> v(3);
    v.reserve(v.max_size() + 1);
  } catch (const std::length_error &e) {
    puts(e.what());
  }
  try {
    std::vector<int> v(3);
    v.insert(v.begin(), v.max_size(), 1);
  } catch (const std::length_error &e) {
    puts("len");
  }
  try {
    std::vector<char> v((size_t)-1);
  } catch (const std::length_error &e) {
    puts(e.what());
  }
}

int main() { lengths(); }
