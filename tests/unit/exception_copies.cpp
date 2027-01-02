// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Exceptions whose objects are copied.
#include <cstdio>
#include <exception>
#include <stdexcept>
struct S {
  int i;
  S(int i) : i(i) { printf("S %d\n", i); }
  S(const S &s) : i(s.i) { printf("copy %d\n", i); }
  ~S() { printf("~S %d\n", i); }
  explicit operator bool() const { return i != 0; }
};
S pick(int a, int b) { return S(a) ?: S(b); }
struct Tracked {
  int id;
  Tracked(int id) : id(id) {
    printf("T %d %d\n", id, std::uncaught_exceptions());
  }
  Tracked(const Tracked &o) : id(o.id + 1) {
    printf("copy %d %d\n", id, std::uncaught_exceptions());
  }
  ~Tracked() { printf("~T %d %d\n", id, std::uncaught_exceptions()); }
};
struct Thrower {
  Thrower() {}
  Thrower(const Thrower &) { throw 1; }
};
int main() {
  printf("%d\n", pick(1, 2).i);
  printf("%d\n", pick(0, 2).i);
  try {
    Tracked t(1);
    throw t;
  } catch (Tracked t) {
    printf("caught %d %d\n", t.id, std::uncaught_exceptions());
  }
  try {
    throw Tracked(5);
  } catch (const Tracked &t) {
    printf("caught %d\n", t.id);
  }
  struct Two {
    Tracked a;
    Thrower x;
    Tracked b;
  };
  try {
    Two t{Tracked(30), Thrower(), Tracked(40)};
    (void)t;
  } catch (int) {
    puts("member");
  }
}
