// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <sys/time.h>
#include <unistd.h>
static volatile sig_atomic_t n;
static volatile long total;
static void h(int s) {
  n++;
  total = total + 1;
}
static void info(int s, siginfo_t *i, void *c) { n += i->si_signo == s; }
int main(void) {
  struct sigaction sa = {0};
  sa.sa_handler = h;
  sa.sa_flags = SA_RESTART;
  sigemptyset(&sa.sa_mask);
  sigaction(SIGALRM, &sa, 0);
  struct sigaction sb = {0};
  sb.sa_sigaction = info;
  sb.sa_flags = SA_SIGINFO;
  sigemptyset(&sb.sa_mask);
  sigaction(SIGUSR1, &sb, 0);
  for (int i = 0; i < 3; i++) {
    ualarm(200, 200);
    while (n < 300 * (i + 1)) {
    }
    ualarm(0, 0);
  }
  long before = total;
  total = 0;
  total += 5;
  ++total;
  printf("%d %ld\n", before >= 900, total);
  n = 0;
  for (int i = 0; i < 1000; i++)
    kill(getpid(), SIGUSR1);
  printf("%d\n", n);
}
