// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Sorting, searching, paths and positioned I/O of the C library.

#define _GNU_SOURCE
#include <fcntl.h>
#include <inttypes.h>
#include <libgen.h>
#include <search.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/uio.h>
#include <sys/utsname.h>
#include <time.h>
#include <unistd.h>
struct item {
  int key;
  const char *name;
};
static int by_key(const void *a, const void *b) {
  int x = ((const struct item *)a)->key, y = ((const struct item *)b)->key;
  return (x > y) - (x < y);
}
static int by_arg(const void *a, const void *b, void *arg) {
  int m = *(int *)arg;
  return *(const int *)a % m - *(const int *)b % m;
}
static int by_string(const void *a, const void *b) {
  return strcmp(*(const char *const *)a, *(const char *const *)b);
}
static int by_int(const void *a, const void *b) {
  return *(const int *)a - *(const int *)b;
}
int main(void) {
  struct item items[] = {{3, "c"}, {1, "a"}, {3, "d"}, {2, "b"}, {1, "e"}};
  qsort(items, 5, sizeof *items, by_key);
  for (int i = 0; i < 5; ++i)
    printf("%d%s ", items[i].key, items[i].name);
  const char *words[] = {"pear",   "apple",  "fig", "date",
                         "cherry", "banana", "kiwi"};
  qsort(words, 7, sizeof *words, by_string);
  for (int i = 0; i < 7; ++i)
    printf("%s ", words[i]);
  printf("\n");
  int ints[8] = {17, 4, 23, 8, 15, 42, 16};
  int mod = 5;
  qsort_r(ints, 7, sizeof(int), by_arg, &mod);
  for (int i = 0; i < 7; ++i)
    printf("%d ", ints[i]);
  size_t n = 7;
  int key = 8;
  int *p = lfind(&key, ints, &n, sizeof(int), by_int);
  printf("%d ", p ? (int)(p - ints) : -1);
  key = 99;
  printf("%d ", lfind(&key, ints, &n, sizeof(int), by_int) == NULL);
  p = lsearch(&key, ints, &n, sizeof(int), by_int);
  printf("%d %zu %d\n", (int)(p - ints), n, ints[7]);
  int *big = malloc(5000 * sizeof(int));
  unsigned x = 1;
  for (int i = 0; i < 5000; ++i) {
    x = x * 1103515245u + 12345u;
    big[i] = (int)(x >> 8) % 100000;
  }
  qsort(big, 5000, sizeof(int), by_int);
  int ok = 1;
  for (int i = 1; i < 5000; ++i)
    ok &= big[i - 1] <= big[i];
  big = reallocarray(big, 6000, sizeof(int));
  printf("%d %d %d\n", ok, big[0], big[4999]);
  free(big);
  printf("%d\n", reallocarray(NULL, (size_t)-1, 16) == NULL);
  const char *paths[] = {"/usr/lib", "/usr/",  "usr", "/",   ".",     "..", "",
                         "//",       "a//b//", "/a",  "//a", "a/b/c", "///"};
  for (int i = 0; i < 13; ++i) {
    char b[32], d[32];
    strcpy(b, paths[i]);
    strcpy(d, paths[i]);
    printf("%s,", basename(b));
    printf("%s ", dirname(d));
  }
  printf("\n");
  char *end;
  intmax_t big_int = strtoimax("-77x", &end, 10);
  printf("%jd %s %ju %jd\n", big_int, end, strtoumax("ff", NULL, 16),
         imaxabs(-3));
  struct utsname u;
  printf("%d %s %d\n", uname(&u), u.sysname, u.release[0] != 0);
  struct timespec t;
  printf("%d %d\n", clock_getres(CLOCK_MONOTONIC, &t), t.tv_nsec > 0);
  char dir[] = "cpp2rust_dir_XXXXXX";
  printf("%d ", mkdtemp(dir) == dir);
  struct stat st;
  printf("%d ", stat(dir, &st) == 0 && S_ISDIR(st.st_mode));
  printf("%d\n", rmdir(dir));
  printf("%d\n", secure_getenv("CPP2RUST_NOT_SET") == NULL);
  int fds[2];
  if (pipe(fds))
    return 1;
  char a[4] = "", b[8] = "";
  struct iovec out[2] = {{"hel", 3}, {"lo, w", 5}};
  struct iovec in[2] = {{a, 3}, {b, 7}};
  printf("%zd ", writev(fds[1], out, 2));
  printf("%zd %s %s\n", readv(fds[0], in, 2), a, b);
  close(fds[0]);
  close(fds[1]);
  int fd = open("cpp2rust_uio.tmp", O_RDWR | O_CREAT | O_TRUNC, 0600);
  char c[6] = "";
  printf("%zd ", pwrite(fd, "abcdef", 6, 0));
  printf("%zd ", pwrite(fd, "XY", 2, 2));
  printf("%zd %s %ld\n", pread(fd, c, 5, 1), c, (long)lseek(fd, 0, SEEK_CUR));
  close(fd);
  unlink("cpp2rust_uio.tmp");
  return 0;
}
