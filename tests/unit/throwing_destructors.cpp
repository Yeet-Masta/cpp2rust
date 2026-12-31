// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The members of an object are destroyed if its destructor throws.

#include <cstdio>
#include <stdexcept>
struct Q {
  const char *n;
  ~Q() { std::printf("~%s ", n); }
};
struct Th {
  Q a{"a"};
  Q b{"b"};
  ~Th() noexcept(false) {
    std::printf("body ");
    throw std::runtime_error("x");
  }
};
struct Der : Th {
  Q c{"c"};
  ~Der() noexcept(false) {}
};
struct CT {
  Q a{"p"};
  Q b{"q"};
  CT() { throw 5; }
};
struct Arr {
  int i;
  static int left;
  Arr() : i(left) {
    if (left++ == 2)
      throw 7;
  }
  ~Arr() { std::printf("~A%d ", i); }
};
int Arr::left = 0;
int main() {
  try {
    Th t;
  } catch (std::exception &e) {
    std::printf("%s\n", e.what());
  }
  try {
    Der t;
  } catch (std::exception &e) {
    std::printf("%s\n", e.what());
  }
  try {
    CT t;
  } catch (int i) {
    std::printf("%d\n", i);
  }
  try {
    Arr a[4];
  } catch (int i) {
    std::printf("%d\n", i);
  }
  Arr::left = 0;
  try {
    auto *p = new Arr[5];
    delete[] p;
  } catch (int i) {
    std::printf("%d\n", i);
  }
  try {
    try {
      throw 1;
    } catch (...) {
      try {
        throw 2.5;
      } catch (double d) {
        std::printf("%g ", d);
      }
      throw;
    }
  } catch (int i) {
    std::printf("%d\n", i);
  }
}
