// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <any>
#include <cstdio>
#include <string>
int main() {
  std::any x = 3, y = std::string("s");
  printf("%d %d\n", x.has_value(), std::any_cast<int>(x));
  printf("%d\n", std::any_cast<char>(&x) == nullptr);
  std::any z = y;
  x = z;
  x = 2.5;
  printf("%s %g\n", std::any_cast<std::string &>(y).c_str(),
         std::any_cast<const double &>(x));
  x.reset();
  y.swap(x);
  printf("%d %d\n", x.has_value(), y.has_value());
}
