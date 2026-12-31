// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <ctype.h>
#include <errno.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
static int apply(int (*f)(int), int x) { return f(x); }
int main(void) {
  printf("%d\n", getppid() > 1);
  printf("%d %d\n", getpgid(-5), errno == ESRCH);
  printf("%d %d\n", access("/dev/null", 0), chdir("/nonexistent"));
  printf("%d\n", errno == ENOENT);
  printf("%d\n", apply(getsid, 0) > 0);
  printf("%f\n", drem(7.5, 2));
  printf("%d\n", nice(0) >= -20);
  errno = 0;
  printf("%ld\n", a64l("abc"));
  printf("%d\n", rmdir("/dev/null"));
  printf("%d\n", errno == ENOTDIR);
  printf("%d %d\n", ffsl(8), usleep(1));
  setenv("X_Y", "1", 1);
  printf("%s\n", getenv("X_Y"));
}
