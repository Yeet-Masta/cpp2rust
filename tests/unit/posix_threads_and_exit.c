// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Attributes and names of threads, and the handlers of fork and quick_exit.

#define _GNU_SOURCE
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/uio.h>
#include <sys/wait.h>
#include <unistd.h>
static void before(void) {
  printf("before\n");
  fflush(stdout);
}
static void before2(void) {
  printf("before2\n");
  fflush(stdout);
}
static void parent(void) {
  printf("parent\n");
  fflush(stdout);
}
static void child(void) { _exit(4); }
static void bye(void) { printf("bye\n"); }
static void bye2(void) {
  printf("bye2\n");
  fflush(stdout);
}
static void *work(void *arg) {
  char name[16];
  pthread_setname_np(pthread_self(), "helper");
  pthread_getname_np(pthread_self(), name, sizeof name);
  printf("%s %d\n", name, *(int *)arg);
  pthread_testcancel();
  return NULL;
}
int main(void) {
  pthread_attr_t attr;
  size_t size;
  pthread_attr_init(&attr);
  printf("%d ", pthread_attr_setstacksize(&attr, 1 << 20));
  pthread_attr_getstacksize(&attr, &size);
  printf("%zu %d\n", size, pthread_attr_setstacksize(&attr, 1) != 0);
  int old, x = 5;
  pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &old);
  printf("%d ", old == PTHREAD_CANCEL_ENABLE);
  pthread_setcancelstate(old, &old);
  printf("%d\n", old == PTHREAD_CANCEL_DISABLE);
  pthread_t t;
  pthread_create(&t, &attr, work, &x);
  pthread_join(t, NULL);
  char name[16];
  pthread_setname_np(pthread_self(), "main-thread");
  pthread_getname_np(pthread_self(), name, sizeof name);
  printf("%s %d\n", name,
         pthread_setname_np(pthread_self(), "a name that is too long") != 0);
  FILE *f = tmpfile();
  char a[] = "abc", b[] = "defg", c[8] = {0};
  struct iovec v[2] = {{a, 3}, {b, 4}};
  printf("%zd ", pwritev(fileno(f), v, 2, 2));
  struct iovec r = {c, 5};
  printf("%zd %s\n", preadv(fileno(f), &r, 1, 3), c);
  fclose(f);
  pthread_atfork(before, parent, NULL);
  pthread_atfork(before2, NULL, child);
  fflush(stdout);
  pid_t p = fork();
  int status;
  waitpid(p, &status, 0);
  printf("%d\n", WEXITSTATUS(status));
  at_quick_exit(bye2);
  at_quick_exit(bye);
  quick_exit(0);
}
