// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static data members that are declared and not defined.
#include <cstdio>
namespace N {
struct counter {
  static unsigned long count;
  counter() { ++count; }
  counter(const counter &) { ++count; }
  ~counter() { --count; }
};
struct other {
  other(int i) : id(i), flag(false) { ++n; }
  static int n;
  static void reset() { n = 0; }
  int id;
  bool flag;
};
} // namespace N
template <class T> struct tc {
  static int k;
  void f() { k++; }
};
int main() {
  puts("ok");
  tc<int> *p = nullptr;
  (void)p;
}
