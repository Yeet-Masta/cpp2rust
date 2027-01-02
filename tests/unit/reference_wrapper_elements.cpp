// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Each way to use a wrapper of a reference in a container.
#include <cstdio>
#include <functional>
#include <vector>
// each way to use a wrapper of a reference in a container
struct Rec {
  int w;
};
void twice(Rec &r) { r.w *= 2; }
int main() {
  Rec a{1}, b{2};
  std::vector<std::reference_wrapper<Rec>> by{a, b};
  for (std::reference_wrapper<Rec> r : by)
    r.get().w++;
  for (auto &r : by)
    r.get().w++;
  for (auto it = by.begin(); it != by.end(); ++it)
    (*it).get().w++;
  for (auto it = by.begin(); it != by.end(); ++it)
    it->get().w++;
  Rec &x = by[0];
  x.w += 10;
  Rec &y = *by.begin();
  y.w += 10;
  twice(by[1]);
  twice(*by.begin());
  const Rec &z = by.front();
  printf("%d %d %d\n", a.w, b.w, z.w);
}
