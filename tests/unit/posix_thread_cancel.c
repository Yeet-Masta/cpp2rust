// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <unistd.h>
static int order[8], used;
static void add(void *p) { order[used++] = *(int *)p; }
static int one = 1, two = 2, three = 3;
static int fds[2];
static void *reader(void *arg) {
  char c;
  pthread_cleanup_push(add, &one);
  pthread_cleanup_push(add, &two);
  read(fds[0], &c, 1);
  add(&three);
  pthread_cleanup_pop(1);
  pthread_cleanup_pop(1);
  return arg;
}
static void *exiter(void *arg) {
  pthread_cleanup_push(add, &one);
  pthread_cleanup_push(add, &two);
  pthread_cleanup_pop(0);
  if (arg)
    pthread_exit(&three);
  pthread_cleanup_pop(1);
  return &two;
}
static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t cv = PTHREAD_COND_INITIALIZER;
static int waiting;
static void unlock(void *p) { pthread_mutex_unlock(p); }
static void *waiter(void *arg) {
  pthread_mutex_lock(&m);
  pthread_cleanup_push(unlock, &m);
  waiting = 1;
  while (1)
    pthread_cond_wait(&cv, &m);
  pthread_cleanup_pop(1);
  return arg;
}
static volatile int stop;
static void *spinner(void *arg) {
  int old;
  pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &old);
  while (!stop)
    usleep(500);
  add(&two);
  pthread_setcancelstate(old, NULL);
  pthread_testcancel();
  add(&three);
  return arg;
}
static void show(const char *name, void *result) {
  printf("%s %s:", name,
         result == PTHREAD_CANCELED ? "cancelled"
         : result                   ? "value"
                                    : "null");
  for (int i = 0; i < used; ++i)
    printf(" %d", order[i]);
  puts("");
  used = 0;
}
static volatile sig_atomic_t handled;
static pthread_t handled_by;
static void h(int s) {
  handled = s;
  handled_by = pthread_self();
}
static void *sleeper(void *arg) {
  while (!handled)
    usleep(500);
  return arg;
}
int main(void) {
  pthread_t t;
  void *r;
  pipe(fds);
  pthread_create(&t, NULL, reader, NULL);
  usleep(10000);
  printf("%d\n", pthread_cancel(t));
  pthread_join(t, &r);
  show("read", r);
  pthread_create(&t, NULL, exiter, &one);
  pthread_join(t, &r);
  show("exit", r);
  pthread_create(&t, NULL, exiter, NULL);
  pthread_join(t, &r);
  show("return", r);
  pthread_create(&t, NULL, waiter, NULL);
  while (1) {
    pthread_mutex_lock(&m);
    int w = waiting;
    pthread_mutex_unlock(&m);
    if (w)
      break;
    usleep(500);
  }
  pthread_cancel(t);
  pthread_join(t, &r);
  show("wait", r);
  printf("%d\n", pthread_mutex_trylock(&m));
  pthread_create(&t, NULL, spinner, NULL);
  pthread_cancel(t);
  usleep(3000);
  stop = 1;
  pthread_join(t, &r);
  show("disabled", r);
  signal(SIGUSR1, h);
  pthread_create(&t, NULL, sleeper, NULL);
  printf("%d\n", pthread_kill(t, 0));
  printf("%d\n", pthread_kill(t, SIGUSR1));
  pthread_join(t, &r);
  printf("%d %d\n", handled == SIGUSR1, pthread_equal(handled_by, t) != 0);
  return 0;
}
