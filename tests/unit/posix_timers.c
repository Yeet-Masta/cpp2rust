// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
static volatile int count, value;
static void h(int s, siginfo_t *i, void *c) {
  ++count;
  value = i->si_value.sival_int;
}
static int runs;
static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t cv = PTHREAD_COND_INITIALIZER;
static void run(union sigval v) {
  pthread_mutex_lock(&m);
  runs += *(int *)v.sival_ptr;
  pthread_cond_signal(&cv);
  pthread_mutex_unlock(&m);
}
int main(void) {
  struct sigaction a = {0};
  a.sa_sigaction = h;
  a.sa_flags = SA_SIGINFO;
  sigaction(SIGRTMIN + 1, &a, NULL);
  timer_t t, u, w;
  struct sigevent e;
  memset(&e, 0, sizeof e);
  printf("%zu\n", sizeof e);
  e.sigev_notify = SIGEV_SIGNAL;
  e.sigev_signo = SIGRTMIN + 1;
  e.sigev_value.sival_int = 5;
  printf("%d\n", timer_create(CLOCK_MONOTONIC, &e, &t));
  struct itimerspec i = {{0, 5000000}, {0, 10000000}}, o;
  printf("%d\n", timer_settime(t, 0, &i, NULL));
  while (count < 3)
    pause();
  printf("%d\n", value);
  timer_gettime(t, &o);
  printf("%d %d\n", o.it_interval.tv_nsec == 5000000,
         o.it_value.tv_nsec <= 5000000);
  printf("%d\n", timer_getoverrun(t) >= 0);
  printf("%d\n", timer_delete(t));
  int step = 2;
  e.sigev_notify = SIGEV_THREAD;
  e.sigev_value.sival_ptr = &step;
  e.sigev_notify_function = run;
  e.sigev_notify_attributes = NULL;
  printf("%d\n", timer_create(CLOCK_REALTIME, &e, &u));
  timer_settime(u, 0, &i, &o);
  printf("%ld %ld\n", (long)o.it_value.tv_sec, o.it_value.tv_nsec);
  pthread_mutex_lock(&m);
  while (runs < 6)
    pthread_cond_wait(&cv, &m);
  pthread_mutex_unlock(&m);
  printf("%d\n", timer_delete(u));
  e.sigev_notify = SIGEV_NONE;
  timer_create(CLOCK_MONOTONIC, &e, &w);
  i.it_value.tv_sec = 100;
  timer_settime(w, 0, &i, NULL);
  timer_gettime(w, &o);
  printf("%ld\n", (long)o.it_value.tv_sec + 1);
  timer_delete(w);
  int r = timer_create(12345, &e, &w);
  printf("%d %d\n", r, errno == EINVAL);
  return 0;
}
