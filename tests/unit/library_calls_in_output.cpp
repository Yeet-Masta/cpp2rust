// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <sstream>
#include <string>
enum class O { A, B };
std::ostream &operator<<(std::ostream &os, O o) {
  static constexpr const char *n[] = {"a", "b"};
  return os << n[static_cast<int>(o)];
}
int main() {
  std::string line = "x;y";
  if (auto c = line.find(';'); c != line.npos)
    line.erase(c);
  size_t used = 0;
  std::cout << std::stoi("0x1f", &used, 0) << used << line << O::B << '\n';
  std::istringstream in("q 1");
  std::string w;
  if (!(in >> w))
    return 1;
  if (std::string a; in >> a)
    std::cout << a << '\n';
  auto z = '"' + w + '"';
  std::cout << z << '\n';
}
