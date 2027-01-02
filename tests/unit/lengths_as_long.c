// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Results of the type ssize_t as other integers.

#define _GNU_SOURCE
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static unsigned long a(const char *s) { return strlen(s); }
static long b(int fd) {
  char c;
  return read(fd, &c, 1);
}
static long c(char *p, char *q) { return p - q; }
static ptrdiff_t d(FILE *f, char **l, size_t *n) { return getline(l, n, f); }
int main(void) {
  char x[4];
  printf("%lu %ld %ld\n", a("abc"), b(-1), c(x + 3, x));
  char *l = 0;
  size_t n = 0;
  long k = getline(&l, &n, stdin);
  printf("%ld %td\n", k, d(stdin, &l, &n));
  return 0;
}
