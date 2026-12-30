// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <initializer_list>
struct G {
  const char *n;
  ~G() { printf("~%s\n", n); }
};
struct Base {
  int v;
  Base(int v) : v(v) {}
  virtual ~Base() { printf("~Base %d\n", v); }
  virtual int id() const { return 1; }
  Base(const Base &o) : v(o.v + 100) { printf("copy\n"); }
};
struct Derived : Base {
  G g;
  Derived(int v) : Base(v), g{"Derived.g"} {}
  int id() const override { return 2; }
};
struct Member {
  G a{"a"};
  G b{"b"};
  Member(bool t) {
    if (t)
      throw 7;
    printf("made\n");
  }
};
struct Deleg {
  G a{"da"};
  Deleg() {}
  Deleg(int) : Deleg() { throw 'c'; }
};
int f(int k) {
  G g{"f"};
  switch (k) {
  case 0:
    throw Derived(5);
  case 1:
    throw "text";
  case 2:
    throw 2.5;
  case 3: {
    static Derived d(9);
    throw &d;
  }
  case 4: {
    Member m(true);
    break;
  }
  case 5: {
    Deleg d(1);
    break;
  }
  case 6: {
    Member m(false);
    break;
  }
  }
  return k;
}
int g(int k) {
  for (int i = 0; i < 3; i++) {
    try {
      if (i == k)
        return i * 10;
      if (i == 0)
        continue;
      if (k == 9 && i == 1)
        break;
      if (k == 8)
        throw i;
    } catch (int e) {
      printf("loop %d\n", e);
      if (e == 2)
        return -2;
    }
  }
  return -1;
}
void nested() {
  try {
    try {
      f(0);
    } catch (const Derived &d) {
      printf("inner %d\n", d.id());
      throw;
    }
  } catch (Base &b) {
    printf("outer %d %d\n", b.id(), b.v);
  }
  try {
    try {
      f(2);
    } catch (int) {
      printf("no\n");
    }
  } catch (...) {
    printf("any\n");
  }
  try {
    try {
      throw 1;
    } catch (int a) {
      throw a + 1;
    }
  } catch (int b) {
    printf("%d\n", b);
  }
}
int main() {
  for (int k = 0; k < 8; k++) {
    try {
      printf("f %d\n", f(k));
    } catch (const Base &b) {
      printf("base %d %d\n", b.id(), b.v);
    } catch (const char *s) {
      printf("str %s\n", s);
    } catch (double d) {
      printf("dbl %g\n", d);
    } catch (const Base *p) {
      printf("ptr %d %d\n", p->id(), p->v);
    } catch (int i) {
      printf("int %d\n", i);
    } catch (...) {
      printf("...\n");
    }
  }
  try {
    f(0);
  } catch (Base b) {
    printf("sliced %d %d\n", b.id(), b.v);
  }
  for (int k : {0, 1, 2, 8, 9})
    printf("g %d\n", g(k));
  nested();
}
