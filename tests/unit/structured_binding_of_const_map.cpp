// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <map>
#include <vector>
struct G {
  std::map<int, std::vector<int>> a;
  int f() const {
    int t = 0;
    for (auto &[n, v] : a)
      t += n + v.size();
    return t;
  }
};
int main() {
  G g;
  g.a[1] = {2, 3};
  std::cout << g.f() << '\n';
}
