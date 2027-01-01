// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Conversions of thrown pointers, and exceptions that destructors throw.

#include <cstdio>
#include <cstdlib>
#include <exception>
struct T {
  T() {}
  T(const T &) { throw 1; }
};
struct Dt {
  ~Dt() noexcept(false) {
    printf("~Dt\n");
    try {
      throw 2;
    } catch (int i) {
      printf("in %d\n", i);
    }
  }
};
struct Bad {
  ~Bad() noexcept(false) { throw 3; }
};
template <class H, class Th> void go(Th t, const char *n) {
  try {
    throw t;
  } catch (H) {
    printf("%s ok\n", n);
  } catch (...) {
    printf("%s no\n", n);
  }
}
int main(int c, char **) {
  try {
    Dt d;
    throw 1;
  } catch (int i) {
    printf("%d\n", i);
  }
  go<void const *const *const *>((void ***)0, "a");
  go<void const *const **>((void ***)0, "b");
  go<int const *const *>((int **)0, "c");
  go<int *const *>((int **)0, "d");
  go<const int **>((int **)0, "e");
  go<const void *>((int *)0, "f");
  try {
    Bad b;
  } catch (int i) {
    printf("bad %d\n", i);
  }
  std::set_terminate([] {
    printf("terminate\n");
    fflush(stdout);
    std::_Exit(0);
  });
  if (c == 1) {
    try {
      Bad b;
      throw 4;
    } catch (...) {
      printf("no\n");
    }
  }
  try {
    throw T();
  } catch (T t) {
    printf("no\n");
  }
}
