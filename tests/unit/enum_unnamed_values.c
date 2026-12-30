// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
enum color { RED, GREEN = 5, BLUE };
typedef enum { X = 1, Y = 2 } xy;
struct p {
  enum color c;
  xy v;
};
int main(int argc, char **argv) {
  enum color c = RED;
  c = argc + 7;
  printf("%d\n", c);
  xy v = X | Y;
  v |= 8;
  printf("%d\n", v);
  v++;
  printf("%d\n", v);
  struct p q = {0, 0};
  printf("%d %d\n", q.c, q.v);
  c = GREEN;
  c++;
  printf("%d\n", c == BLUE);
  c += 2;
  printf("%d\n", c);
  switch (c) {
  case RED:
    puts("r");
    break;
  case 8:
    puts("eight");
    break;
  default:
    puts("d");
  }
  unsigned u = v;
  printf("%u %d\n", u, v & Y ? 1 : 0);
  int arr[7] = {0};
  arr[BLUE] = 3;
  printf("%d\n", arr[BLUE]);
}
