// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <sys/wait.h>
#include <unistd.h>

pid_t f1(int *a0) { return wait(a0); }

pid_t f2(pid_t a0, int *a1, int a2) { return waitpid(a0, a1, a2); }

int f3(const char *a0, char *const *a1) { return execv(a0, a1); }

int f4(const char *a0, char *const *a1) { return execvp(a0, a1); }

int f5(const char *a0, char *const *a1, char *const *a2) {
  return execve(a0, a1, a2);
}

int f6(const char *a0, char *const *a1, char *const *a2) {
  return execvpe(a0, a1, a2);
}

int (*f7)(const char *, const char *, ...) = execl;

int (*f8)(const char *, const char *, ...) = execlp;

int (*f9)(const char *, const char *, ...) = execle;

pid_t f10(void) { return vfork(); }

pid_t f11(void) { return fork(); }

int f12(int a0, unsigned a1, int *a2, int a3) {
  return __cpp2rust_waitid(a0, a1, a2, a3);
}

int f13(int a0, char *const *a1, char *const *a2) {
  return fexecve(a0, a1, a2);
}

#ifdef __linux__
int f14(int a0, const char *a1, char *const *a2, char *const *a3, int a4) {
  return execveat(a0, a1, a2, a3, a4);
}
#endif
