// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>
static volatile sig_atomic_t n, code, ok, value;
static void h(int s) { n += s; }
static void info(int s, siginfo_t *i, void *c) {
  n = s;
  code = i->si_code;
  ok = i->si_pid == getpid() && i->si_uid == getuid() && i->si_signo == s;
  value = i->si_value.sival_int;
}
int main(void) {
  struct sigaction sa, old;
  memset(&sa, 0, sizeof sa);
  sa.sa_handler = h;
  sigemptyset(&sa.sa_mask);
  sigaddset(&sa.sa_mask, SIGUSR2);
  sa.sa_flags = SA_RESTART;
  printf("%d\n", sigaction(SIGUSR1, &sa, &old));
  printf("%d\n", old.sa_handler == SIG_DFL);
  raise(SIGUSR1);
  printf("%d\n", n == SIGUSR1);
  sigaction(SIGUSR1, NULL, &old);
  printf("%d %d %d\n", old.sa_handler == h, sigismember(&old.sa_mask, SIGUSR2),
         sigismember(&old.sa_mask, SIGINT));
  struct sigaction si = {.sa_sigaction = info, .sa_flags = SA_SIGINFO};
  sigemptyset(&si.sa_mask);
  sigaction(SIGUSR1, &si, &old);
  printf("%d\n", old.sa_handler == h);
  kill(getpid(), SIGUSR1);
  printf("%d %d %d\n", n == SIGUSR1, code == SI_USER, ok);
  sigaction(SIGUSR1, NULL, &old);
  printf("%d %d\n", old.sa_sigaction == info, (old.sa_flags & SA_SIGINFO) != 0);
  sigset_t set, prev, pend;
  sigemptyset(&set);
  sigaddset(&set, SIGUSR2);
  signal(SIGUSR2, h);
  sigprocmask(SIG_BLOCK, &set, &prev);
  n = 0;
  raise(SIGUSR2);
  sigpending(&pend);
  printf("%d %d\n", n, sigismember(&pend, SIGUSR2));
  sigprocmask(SIG_SETMASK, &prev, NULL);
  printf("%d\n", n == SIGUSR2);
  sigprocmask(SIG_BLOCK, &set, NULL);
  kill(getpid(), SIGUSR2);
  int got = 0;
  sigwait(&set, &got);
  printf("%d\n", got == SIGUSR2);
  kill(getpid(), SIGUSR2);
  n = 0;
  sigset_t none;
  sigemptyset(&none);
  printf("%d %d %d\n", sigsuspend(&none), errno == EINTR, n == SIGUSR2);
  sa.sa_flags = SA_RESETHAND;
  sigaction(SIGUSR1, &sa, NULL);
  n = 0;
  raise(SIGUSR1);
  sigaction(SIGUSR1, NULL, &old);
  printf("%d %d\n", n == SIGUSR1, old.sa_handler == SIG_DFL);
  printf("%d %d\n", sigaction(SIGKILL, &sa, NULL), errno == EINVAL);
  printf("%d %d\n", sigaddset(&set, 99), errno == EINVAL);
  sigfillset(&set);
  printf("%d %zu %zu\n", sigismember(&set, SIGTERM), sizeof(siginfo_t),
         sizeof(struct sigaction));
}
