// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Classes derived from std::string, with its constructors.
#include <cstdio>
#include <string>
struct A : std::string {
  A(std::initializer_list<char> s) : std::string(s) {}
};
struct B : std::string {
  B(const char *p, const char *q) : std::string(p, q) {}
};
int main() {
  A a{'a', 'b'};
  printf("%s\n", a.c_str());
  const char *s = "abcd";
  B b(s, s + 3);
  printf("%s\n", b.c_str());
}
