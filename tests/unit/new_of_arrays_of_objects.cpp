// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// New arrays of arrays of objects with constructors, one of which throws.

#include <cstdio>
int made = 0;
struct T {
  int id;
  T() : id(made++) {
    if (made == 6)
      throw 5;
  }
  ~T() { printf("~%d ", id); }
};
typedef T Grid[2][2];
int main() {
  try {
    Grid *g = new Grid[2];
    delete[] g;
  } catch (int e) {
    printf("caught %d\n", e);
  }
  Grid *g = new Grid[1];
  printf("%d ", g[0][1][0].id);
  delete[] g;
  int n = 2;
  auto *h = new Grid[n]{};
  printf("%d\n", h[1][1][1].id);
  delete[] h;
  printf("\n");
}
