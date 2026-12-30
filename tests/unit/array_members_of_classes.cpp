// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
#include <vector>
struct A {
  std::string t[2];
};
struct B {
  std::string t[2];
  int x = 1;
  std::vector<int> v[2][3];
};
struct C {
  std::string t[2];
  C() {}
};
struct D {
  std::string t[2]{"a", "b"};
  std::string u[2] = {"c"};
};
int main() {
  A a;
  a.t[0] = "q";
  B b;
  b.v[1][2].push_back(3);
  C c;
  D d;
  c.t[1] = "w";
  std::string loc[2];
  loc[1] = "e";
  static std::string st[2];
  B *p = new B[2];
  p[1].t[1] = "z";
  B e = b;
  e.v[1][2].push_back(5);
  std::cout << a.t[0] << b.t[1] << b.v[1][2].size() << c.t[1] << d.t[1]
            << d.u[0] << d.u[1] << loc[1] << st[0] << p[1].t[1] << e.v[1][2][1]
            << '\n';
  delete[] p;
}
