// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <grp.h>

typedef struct group t1;

struct group *f1(gid_t a0) { return getgrgid(a0); }

struct group *f2(const char *a0) { return getgrnam(a0); }

int f3(gid_t a0, struct group *a1, char *a2, size_t a3, struct group **a4) {
  return getgrgid_r(a0, a1, a2, a3, a4);
}

int f4(const char *a0, struct group *a1, char *a2, size_t a3,
       struct group **a4) {
  return getgrnam_r(a0, a1, a2, a3, a4);
}

struct group *f5(void) { return getgrent(); }
