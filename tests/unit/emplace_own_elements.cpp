// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
#include <vector>
int main() {
  std::vector<std::string> v;
  v.reserve(8);
  v.push_back("a");
  std::string &r = v[0];
  std::cout << 1;
  v.push_back(r);
  std::cout << 2;
  v.emplace_back(r);
  std::cout << 3;
  const std::string &c = r;
  v.emplace_back(c);
  std::cout << 4;
  v.emplace_back(std::move(r));
  std::cout << 5;
  v.insert(v.begin(), v[1]);
  std::cout << 6 << v.size() << '\n';
}
