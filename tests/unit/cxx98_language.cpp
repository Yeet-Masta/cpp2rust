// ADDITIONAL_COMPILE_FLAGS: -std=c++03
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// What C++11 changed.
#include <iostream>
#include <stdexcept>
struct T {
  ~T() { throw std::runtime_error("from a destructor"); }
};
struct U {
  T t;
};
struct V : U {
  ~V() { std::cout << "~V\n"; }
};
int main() {
  try {
    V v;
  } catch (const std::exception &e) {
    std::cout << e.what() << '\n';
  }
  int a[] = {3.5, 2};
  char *s = "text";
#define X "y"
  std::cout << a[0] << s << "x" X << '\n';
}
