// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <fts.h>, which walk through directories.
#define _GNU_SOURCE
#include <fcntl.h>
#include <fts.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
static int by_name(const FTSENT **a, const FTSENT **b) {
  return strcmp((*a)->fts_name, (*b)->fts_name);
}
static void walk(char *const *paths, int options, int skip) {
  FTS *fts = fts_open(paths, options, by_name);
  FTSENT *e;
  while ((e = fts_read(fts))) {
    printf("%d %d %s %s %s", e->fts_info, e->fts_level, e->fts_name,
           e->fts_path, e->fts_accpath);
    if (e->fts_info == FTS_F)
      printf(" %ld", (long)e->fts_statp->st_size);
    if (e->fts_info == FTS_DC)
      printf(" %s", e->fts_cycle->fts_name);
    if (e->fts_info == FTS_NS)
      printf(" %s", strerror(e->fts_errno));
    puts("");
    if (skip && e->fts_info == FTS_D && !strcmp(e->fts_name, "b"))
      fts_set(fts, e, FTS_SKIP);
    if (skip && e->fts_info == FTS_SL)
      fts_set(fts, e, FTS_FOLLOW);
    if (skip && e->fts_info == FTS_D && strcmp(e->fts_name, "b"))
      for (FTSENT *c = fts_children(fts, 0); c; c = c->fts_link)
        printf("  child %s %d\n", c->fts_name, c->fts_info);
    if (e->fts_info == FTS_D)
      e->fts_number = 7;
    if (e->fts_info == FTS_DP && e->fts_number != 7)
      puts("number");
  }
  printf("%d\n", fts_close(fts));
}
int main(void) {
  char dir[] = "/tmp/cpp2rust-fts-XXXXXX";
  mkdtemp(dir);
  chdir(dir);
  mkdir("t", 0700);
  mkdir("t/a", 0700);
  mkdir("t/b", 0700);
  mkdir("t/b/c", 0700);
  mkdir("t/a/empty", 0700);
  const char *files[] = {"t/z", "t/b/f1", "t/b/c/f2", "t/a/f3"};
  for (int i = 0; i < 4; ++i) {
    int fd = open(files[i], O_CREAT | O_WRONLY, 0600);
    write(fd, "12345", i + 1);
    close(fd);
  }
  symlink("none", "t/broken");
  symlink("z", "t/link");
  symlink("..", "t/b/up");
  char *paths[] = {"t", 0}, *two[] = {"t/b", "nothing", "t/z", 0};
  walk(paths, FTS_PHYSICAL | FTS_NOCHDIR, 0);
  walk(paths, FTS_LOGICAL | FTS_NOCHDIR, 0);
  walk(two, FTS_PHYSICAL | FTS_NOCHDIR, 1);
  walk(paths, FTS_PHYSICAL | FTS_NOCHDIR, 1);
  walk(paths, FTS_PHYSICAL | FTS_NOCHDIR | FTS_NOSTAT | FTS_SEEDOT, 0);
  // remove
  FTS *fts = fts_open(paths, FTS_PHYSICAL, 0);
  FTSENT *e;
  int n = 0;
  while ((e = fts_read(fts))) {
    if (e->fts_info == FTS_D)
      continue;
    n += remove(e->fts_accpath) == 0;
  }
  fts_close(fts);
  printf("%d\n", n);
  chdir("/");
  printf("%d\n", rmdir(dir));
  printf("%d\n", fts_open(paths, 0x1000, 0) == 0);
}
