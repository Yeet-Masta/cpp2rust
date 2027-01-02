// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to functions of the C library that take and return structs.

#define _GNU_SOURCE
#include <libgen.h>
#include <search.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef char *(*path_fn)(char *);
int main(void) {
  path_fn fns[2] = {basename, dirname};
  char a[] = "/usr/lib/x.so", b[] = "/usr/lib/x.so";
  printf("%s %s\n", fns[0](a), fns[1](b));
  div_t (*d)(int, int) = div;
  div_t r = d(17, 5);
  printf("%d %d\n", r.quot, r.rem);
  ldiv_t (*ld)(long, long) = ldiv;
  printf("%ld\n", ld(100, 7).rem);
  ENTRY *(*hs)(ENTRY, ACTION) = hsearch;
  hcreate(10);
  ENTRY e = {"k", "v"};
  hs(e, ENTER);
  printf("%s\n", (char *)hs(e, FIND)->data);
  hdestroy();
  ssize_t (*gl)(char **, size_t *, FILE *) = getline;
  char *line = NULL;
  size_t n = 0;
  FILE *f = tmpfile();
  fputs("one\ntwo\n", f);
  rewind(f);
  while (gl(&line, &n, f) > 0)
    printf("%s", line);
  free(line);
  fclose(f);
  printf("%d\n", (int)offsetof(
                     struct {
                       char a;
                       struct {
                         short s;
                         int q;
                       } in;
                     },
                     in.q));
  return 0;
}
