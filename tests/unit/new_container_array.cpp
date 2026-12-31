// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
#include <vector>
int main() {
  int n = 3;
  auto *p = new std::vector<int>[n];
  p[1].push_back(2);
  std::cout << p[1].size() << p[0].size() << '\n';
  delete[] p;
  std::vector<std::string> *q = new std::vector<std::string>[n]();
  q[2].push_back("a");
  std::cout << q[2][0] << '\n';
  delete[] q;
}
