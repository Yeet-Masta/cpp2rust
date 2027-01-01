// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Unions of structs whose copies are deleted.

#include <cstdio>
#include <cstring>
struct Tail {
  unsigned short n;
  unsigned char a[1];
  Tail() = default;
  Tail(const Tail &) = delete;
  void operator=(const Tail &) = delete;
  int get(int i) const { return a[i]; }
};
struct F0 {
  unsigned short format;
  Tail t;
  int sum() const { return t.get(0) + t.n; }
};
struct F2 {
  unsigned short format;
  unsigned short v[3];
};
struct Look {
  union {
    unsigned short format;
    F0 f0;
    F2 f2;
  } u;
  int get() const {
    switch (u.format) {
    case 0:
      return u.f0.sum();
    case 2:
      return u.f2.v[1];
    default:
      return -1;
    }
  }
};
int main() {
  alignas(4) unsigned char a[8] = {0, 0, 5, 0, 7, 0, 0, 0},
                           b[8] = {2, 0, 1, 0, 9, 0, 3, 0};
  std::printf("%d %d\n", reinterpret_cast<const Look *>(a)->get(),
              reinterpret_cast<const Look *>(b)->get());
}
