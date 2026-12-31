// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <iostream>
#include <string>
struct U {
  union {
    double d;
    std::string *s;
    int *p;
  };
  U() : d(0) {}
  void swap(U &j) {
    char t[sizeof(d)];
    std::copy_n(reinterpret_cast<char *>(&d), sizeof t, t);
    d = j.d;
    std::copy_n(t, sizeof t, reinterpret_cast<char *>(&j.d));
  }
};
int main() {
  U a, b;
  a.s = new std::string("hey");
  b.d = 2.5;
  a.swap(b);
  std::cout << *b.s << a.d << '\n';
  delete b.s;
}
