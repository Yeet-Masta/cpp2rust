// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <dirent.h>

typedef DIR *t1;
typedef struct dirent t2;
typedef DIR t3;

DIR *f1(const char *name) { return opendir(name); }

struct dirent *f2(DIR *dirp) { return readdir(dirp); }

int f3(DIR *dirp) { return closedir(dirp); }

void f4(DIR *a0) { return rewinddir(a0); }

long f5(DIR *a0) { return telldir(a0); }

void f6(DIR *a0, long a1) { return seekdir(a0, a1); }

DIR *f7(int a0) { return fdopendir(a0); }

int f8(const char *a0, struct dirent ***a1, int (*a2)(const struct dirent *),
       int (*a3)(const struct dirent **, const struct dirent **)) {
  return scandir(a0, a1, a2, a3);
}

int f9(const struct dirent **a0, const struct dirent **a1) {
  return alphasort(a0, a1);
}

int f10(DIR *a0, struct dirent *a1, struct dirent **a2) {
  return readdir_r(a0, a1, a2);
}

int f11(DIR *a0) { return dirfd(a0); }

#ifdef __linux__
int f12(const struct dirent **a0, const struct dirent **a1) {
  return versionsort(a0, a1);
}
#endif
