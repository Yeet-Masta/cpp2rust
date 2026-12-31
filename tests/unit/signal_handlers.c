// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <unistd.h>
static volatile sig_atomic_t flag;
static volatile int count;
static void on_alarm(int s) { flag = s; }
static void on_user(int s) { count += s == SIGUSR1 ? 1 : 10; }
static int twice(int x) { return 2 * x; }
int main(void) {
  printf("%d\n", signal(SIGALRM, on_alarm) == SIG_DFL);
  alarm(1);
  while (!flag) {
  }
  printf("%d\n", flag == SIGALRM);
  printf("%d\n", signal(SIGUSR1, on_user) == SIG_DFL);
  printf("%d\n", signal(SIGUSR2, SIG_IGN) == SIG_DFL);
  printf("%d %d\n", raise(SIGUSR1), raise(SIGUSR2));
  printf("%d\n", count);
  printf("%d\n", signal(SIGUSR2, on_user) == SIG_IGN);
  kill(getpid(), SIGUSR2);
  printf("%d\n", count);
  printf("%d\n", signal(SIGUSR1, on_alarm) == on_user);
  raise(SIGUSR1);
  printf("%d %d\n", count, flag == SIGUSR1);
  printf("%d\n", signal(SIGUSR1, SIG_IGN) == on_alarm);
  raise(SIGUSR1);
  printf("%d\n", signal(SIGUSR1, SIG_DFL) == SIG_IGN);
  printf("%d\n", signal(1000, on_user) == SIG_ERR);
  flag = 0;
  alarm(1);
  unsigned left = sleep(5);
  printf("%d %d\n", left >= 3, flag != 0);
  alarm(1);
  printf("%d\n", pause());
  uintptr_t address = (uintptr_t)on_user;
  void (*f)(int) = (void (*)(int))address;
  printf("%d %d\n", f == on_user, address != 0);
  (void)twice;
  return 0;
}
