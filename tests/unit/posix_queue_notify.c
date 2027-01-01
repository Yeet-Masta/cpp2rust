// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <mqueue.h>
#include <pthread.h>
#include <semaphore.h>
#include <signal.h>
#include <stdio.h>
#include <unistd.h>
static mqd_t queue;
static sem_t done;
static void on_message(union sigval value) {
  // The thread is given no blocked signals.
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGUSR1);
  pthread_sigmask(SIG_BLOCK, &set, 0);
  char text[16];
  mq_receive(queue, text, sizeof text, 0);
  printf("%s %d\n", text, value.sival_int);
  sem_post(&done);
}
int main(void) {
  // Before the threads that inherit it.
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGUSR1);
  sigprocmask(SIG_BLOCK, &set, 0);
  char name[64];
  snprintf(name, sizeof name, "/cpp2rust-notify-%d", (int)getpid());
  struct mq_attr attr = {.mq_maxmsg = 2, .mq_msgsize = 16};
  queue = mq_open(name, O_CREAT | O_RDWR, 0600, &attr);
  sem_init(&done, 0, 0);
  struct sigevent event = {.sigev_notify = SIGEV_THREAD,
                           .sigev_notify_function = on_message};
  event.sigev_value.sival_int = 42;
  printf("%d\n", mq_notify(queue, &event));
  mq_send(queue, "hello", 6, 0);
  sem_wait(&done);
  struct sigevent by_signal = {.sigev_notify = SIGEV_SIGNAL,
                               .sigev_signo = SIGUSR1};
  by_signal.sigev_value.sival_int = 7;
  printf("%d\n", mq_notify(queue, &by_signal));
  printf("%d", mq_notify(queue, &by_signal));
  printf(" %d\n", errno == EBUSY);
  mq_send(queue, "again", 6, 0);
  siginfo_t info;
  printf("%d %d\n", sigwaitinfo(&set, &info) == SIGUSR1,
         info.si_value.sival_int);
  printf("%d\n", mq_notify(queue, 0));
  mq_close(queue);
  mq_unlink(name);
  return 0;
}
