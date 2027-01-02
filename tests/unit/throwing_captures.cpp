// ADDITIONAL_COMPILE_FLAGS: -std=c++14
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Captures whose copies throw destroy the ones before them.

#include <cstdio>
#include <string>
struct T {
  int id;
  static int live;
  T(int i) : id(i) { ++live; }
  T(const T &o) : id(o.id + 10) {
    if (o.id == 3)
      throw 1;
    ++live;
    printf("c%d ", id);
  }
  ~T() {
    --live;
    printf("d%d ", id);
  }
};
int T::live;
struct H {
  T a, b;
  H(const T &x, const T &y) : a(x), b(y) {}
};
struct Ag {
  T a, b, c;
};
int main() {
  T x(1), y(2), z(3);
  try {
    auto l = [x, y, z] { return x.id + y.id + z.id; };
    l();
  } catch (int) {
    printf("| %d\n", T::live);
  }
  try {
    auto l = [x, p = std::string("s"), y] { return x.id + y.id; };
    printf("%d ", l());
  } catch (int) {
  }
  printf("| %d\n", T::live);
  try {
    H h(x, z);
  } catch (int) {
    printf("| %d\n", T::live);
  }
  try {
    Ag g{x, y, z};
  } catch (int) {
    printf("| %d\n", T::live);
  }
  try {
    T arr[3] = {x, y, z};
  } catch (int) {
    printf("| %d\n", T::live);
  }
  try {
    [&, x, z] { printf("%d", x.id + z.id); }();
  } catch (int) {
    printf("| %d\n", T::live);
  }
}
