// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Conditional expressions whose branches assign to objects, as statements.
#include <cstdio>
#include <string>
struct P {
  int v;
  P &operator=(int n) {
    v = n;
    return *this;
  }
  P &operator+=(int n) {
    v += n;
    return *this;
  }
};
int main() {
  int a = 1, b = 2;
  P p{1}, q{2};
  std::string s = "x", t = "y";
  a ? p = 5 : q = 6;
  a ? (p += 1) : (q += 2);
  a ? (void)(p = 9, b) : (void)0;
  printf("%d %d %d\n", p.v, q.v, b);
  a ? s = "abc" : t = "def";
  a ? s += "z" : s;
  !a ? s : (t += "w");
  printf("%s %s\n", s.c_str(), t.c_str());
  for (int i = 0; i < 4; i & 1 ? i += 1 : i += 2)
    b += i;
  (a ? b : a) = 40;
  a ? (b++, b = b * 2) : b;
  printf("%d %d\n", a, b);
  (a ? p : q) = 77;
  (a ? (b = 3) : (a = 4)) += 2;
  printf("%d %d %d\n", p.v, a, b);
}
