// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <unistd.h>
static volatile sig_atomic_t handled;
static pthread_t handled_by;
static void h(int s) {
  handled = s;
  handled_by = pthread_self();
}
static void *sleeper(void *arg) {
  *(pthread_t *)arg = pthread_self();
  while (!handled)
    usleep(500);
  return 0;
}
int main(void) {
  pthread_t t, self;
  signal(SIGUSR1, h);
  pthread_create(&t, 0, sleeper, &self);
  usleep(2000);
  pthread_kill(t, SIGUSR1);
  pthread_join(t, 0);
  printf("%d %d\n", handled_by == t, self == t);
  return 0;
}
