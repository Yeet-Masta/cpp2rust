// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The vectors of strings of <argz.h> and <envz.h>.
#define _GNU_SOURCE
#include <argz.h>
#include <envz.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static void show(const char *z, size_t n) {
  printf("%zu %zu:", n, argz_count(z, n));
  for (char *e = 0; (e = argz_next(z, n, e));)
    printf(" [%s]", e);
  puts("");
}
int main(void) {
  char *args[] = {"one", "", "three", 0};
  char *z;
  size_t n;
  printf("%d\n", argz_create(args, &z, &n));
  show(z, n);
  argz_add(&z, &n, "four");
  show(z, n);
  argz_add_sep(&z, &n, ":a::b:", ':');
  show(z, n);
  argz_append(&z, &n, "x\0y", 4);
  show(z, n);
  argz_insert(&z, &n, z, "zero");
  show(z, n);
  argz_insert(&z, &n, z + 7, "mid");
  show(z, n);
  argz_insert(&z, &n, 0, "end");
  show(z, n);
  printf("%d\n", argz_insert(&z, &n, z + n, "no"));
  argz_delete(&z, &n, argz_next(z, n, z));
  show(z, n);
  unsigned count = 1;
  argz_replace(&z, &n, "r", "RR", &count);
  show(z, n);
  printf("%u\n", count);
  char **v = malloc((argz_count(z, n) + 1) * sizeof *v);
  argz_extract(z, n, v);
  for (int i = 0; v[i]; ++i)
    printf("%s,", v[i]);
  puts("");
  argz_stringify(z, n, '|');
  puts(z);
  free(v);
  free(z);
  argz_create_sep("::a:b::c", ':', &z, &n);
  show(z, n);
  free(z);
  argz_create_sep("", ':', &z, &n);
  show(z, n);
  argz_create_sep("::", ':', &z, &n);
  show(z, n);
  free(z);
  z = 0;
  n = 0;
  envz_add(&z, &n, "A", "1");
  envz_add(&z, &n, "B", 0);
  envz_add(&z, &n, "C", "3=4");
  show(z, n);
  printf("%s %d %s %d\n", envz_get(z, n, "A"), envz_get(z, n, "B") == 0,
         envz_get(z, n, "C"), envz_entry(z, n, "D") == 0);
  envz_add(&z, &n, "A", "new");
  show(z, n);
  char *y = 0;
  size_t m = 0;
  envz_add(&y, &m, "A", "other");
  envz_add(&y, &m, "E", "5");
  envz_merge(&z, &n, y, m, 0);
  show(z, n);
  envz_merge(&z, &n, y, m, 1);
  show(z, n);
  envz_strip(&z, &n);
  show(z, n);
  envz_remove(&z, &n, "C");
  show(z, n);
  free(z);
  free(y);
}
