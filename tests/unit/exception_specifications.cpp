// ADDITIONAL_COMPILE_FLAGS: -std=c++14
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The lists of exceptions of C++14, and std::unexpected.

#include <cstdio>
#include <cstdlib>
#include <exception>
#include <string>
struct One {};
struct Two {
  int v;
  Two(int v) : v(v) {}
};
struct Three : Two {
  Three() : Two(3) {}
};
struct Guard {
  const char *n;
  ~Guard() { printf("~%s\n", n); }
};
void one() throw(Two) {
  Guard g{"one"};
  throw One();
}
void three() throw(Two, int) { throw Three(); }
void bad() throw(std::bad_exception) { throw 1; }
int value(int x) throw(int) {
  if (x)
    throw x;
  return 5;
}
std::string str(bool t) throw(const char *) {
  if (t)
    throw "text";
  return "ok";
}
struct M {
  M(int i) {
    if (i)
      throw i;
  }
};
struct C {
  M m;
  C(int i) throw (int) : m(i) { printf("C\n"); }
  void none() throw() { throw 2; }
};
void to_two() {
  try {
    throw;
  } catch (One &) {
    throw Two(7);
  }
}
void to_str() { throw "other"; }
template <class T> void tmpl(T t) throw(T) { throw t; }
int main() {
  auto old = std::set_unexpected(to_two);
  try {
    one();
  } catch (Two &t) {
    printf("two %d\n", t.v);
  }
  try {
    three();
  } catch (Two &t) {
    printf("two %d\n", t.v);
  }
  try {
    value(3);
  } catch (int i) {
    printf("int %d\n", i);
  }
  printf("%d %s\n", value(0), str(false).c_str());
  try {
    str(true);
  } catch (const char *s) {
    printf("%s\n", s);
  }
  try {
    C c(0);
    C d(4);
  } catch (int i) {
    printf("int %d\n", i);
  }
  try {
    tmpl(2.5);
  } catch (double d) {
    printf("%g\n", d);
  }
  std::set_unexpected(to_str);
  try {
    bad();
  } catch (std::bad_exception &) {
    printf("bad\n");
  }
  printf("%d\n", std::get_unexpected() == to_str);
  std::set_terminate([] {
    printf("terminate\n");
    fflush(stdout);
    std::_Exit(0);
  });
  C(0).none();
}
