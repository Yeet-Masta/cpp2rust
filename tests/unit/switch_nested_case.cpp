// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
int copy(int n) {
  int c = 0;
  int k = (n + 3) / 4;
  switch (n % 4) {
  case 0:
    do {
      c++;
    case 3:
      c++;
    case 2:
      c++;
    case 1:
      c++;
    } while (--k > 0);
  }
  return c;
}
int nest(int x) {
  int r = 0;
  switch (x) {
  case 1:
    if (r) {
    case 2:
      r += 5;
    }
    r++;
    break;
  case 3: {
    r = 9;
  case 4:
    r++;
  }
  default:
    r += 100;
  }
  return r;
}
int main() {
  for (int i = 1; i < 9; i++)
    printf("%d ", copy(i));
  for (int i = 0; i < 5; i++)
    printf("%d ", nest(i));
  printf("\n");
}
