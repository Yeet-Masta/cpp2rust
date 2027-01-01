// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Algorithms on std::vector<bool>.
#include <algorithm>
#include <cstdio>
#include <deque>
#include <stdexcept>
#include <vector>

static void algorithms() {
  std::vector<bool> v{true, false, true, true}, w(4);
  std::copy(v.begin(), v.end(), w.begin());
  printf("%d %td\n", v == w, std::find(v.begin(), v.end(), false) - v.begin());
  std::copy_backward(v.begin(), v.begin() + 3, w.end());
  printf("%d%d%d%d\n", (int)w[0], (int)w[1], (int)w[2], (int)w[3]);
  std::vector<bool> f{false};
  printf("%td\n", std::find_first_of(v.begin(), v.end(), f.begin(), f.end()) -
                      v.begin());
  w.flip();
  std::fill(w.begin(), w.end(), true);
  printf("%td\n", std::count(w.begin(), w.end(), true));
}

int main() { algorithms(); }
