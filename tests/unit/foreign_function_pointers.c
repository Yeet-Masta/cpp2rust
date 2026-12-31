// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to the same function of C are equal.

#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <strings.h>
#include <unistd.h>
typedef pid_t (*get)(void);
static get table[] = {getppid, getpid, getppid};
static get choose(int parent) { return parent ? getppid : getpid; }
int main(void) {
  printf("%d %d %d\n", table[0] == table[2], table[0] == table[1],
         choose(1) == table[0]);
  printf("%d\n", choose(0)() == getpid());
  int (*bits)(int) = ffs;
  printf("%d %d\n", bits(8), bits == ffs);
  int (*load)(double *, int) = getloadavg;
  double x[3];
  printf("%d %d\n", load(x, 3), load == getloadavg);
  return 0;
}
