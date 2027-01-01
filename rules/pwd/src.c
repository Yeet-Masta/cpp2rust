// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <pwd.h>

typedef struct passwd t1;

struct passwd *f1(uid_t uid) { return getpwuid(uid); }

int f2(uid_t uid, struct passwd *pwd, char *buf, size_t buflen,
       struct passwd **result) {
  return getpwuid_r(uid, pwd, buf, buflen, result);
}

struct passwd *f3(const char *a0) { return getpwnam(a0); }

int f4(const char *a0, struct passwd *a1, char *a2, size_t a3,
       struct passwd **a4) {
  return getpwnam_r(a0, a1, a2, a3, a4);
}

struct passwd *f5(void) { return getpwent(); }

#ifdef __linux__
#include <stdio.h>

int f6(const struct passwd *a0, FILE *a1) { return putpwent(a0, a1); }
#endif

#ifdef __linux__
int f7(struct passwd *a0, char *a1, size_t a2, struct passwd **a3) {
  return getpwent_r(a0, a1, a2, a3);
}

struct passwd *f8(FILE *a0) { return fgetpwent(a0); }

int f9(FILE *a0, struct passwd *a1, char *a2, size_t a3, struct passwd **a4) {
  return fgetpwent_r(a0, a1, a2, a3, a4);
}
#endif
