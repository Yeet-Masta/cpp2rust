// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Wrappers made from a range of objects.
#include <cstdio>
#include <functional>
#include <vector>
// wrappers made from a range of objects
struct Rec {
  int w;
};
int main() {
  std::vector<Rec> v{{1}, {2}};
  std::vector<std::reference_wrapper<Rec>> by(v.begin(), v.end());
  std::vector<std::reference_wrapper<const Rec>> more(v.cbegin(), v.cend());
  by[0].get().w = 7;
  printf("%d %d\n", more[0].get().w, v[1].w);
  by.assign(v.rbegin(), v.rend());
  printf("%d\n", by[0].get().w);
}
