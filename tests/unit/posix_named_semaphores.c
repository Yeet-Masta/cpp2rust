// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <mqueue.h>
#include <pthread.h>
#include <semaphore.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
static sem_t *shared;
static void *post(void *arg) {
  sem_post(shared);
  return arg;
}
int main(void) {
  char name[64];
  snprintf(name, sizeof name, "/cpp2rust-sem-%d", (int)getpid());
  shared = sem_open(name, O_CREAT | O_EXCL, 0600, 1);
  printf("%d\n", shared != SEM_FAILED);
  printf("%d %d\n", sem_open(name, O_CREAT | O_EXCL, 0600, 1) == SEM_FAILED,
         errno == EEXIST);
  int value;
  sem_getvalue(shared, &value);
  printf("%d\n", value);
  sem_wait(shared);
  printf("%d %d\n", sem_trywait(shared), errno == EAGAIN);
  pthread_t t;
  pthread_create(&t, 0, post, 0);
  sem_wait(shared);
  pthread_join(t, 0);
  struct timespec until;
  clock_gettime(CLOCK_REALTIME, &until);
  until.tv_nsec += 1000000;
  if (until.tv_nsec >= 1000000000) {
    until.tv_nsec -= 1000000000;
    until.tv_sec++;
  }
  printf("%d %d\n", sem_timedwait(shared, &until), errno == ETIMEDOUT);
  printf("%d\n", sem_close(shared));
  printf("%d\n", sem_unlink(name));
  printf("%d %d\n", sem_unlink(name), errno == ENOENT);
  snprintf(name, sizeof name, "/cpp2rust-mq-%d", (int)getpid());
  struct mq_attr attr = {.mq_maxmsg = 4, .mq_msgsize = 32};
  mqd_t q = mq_open(name, O_CREAT | O_RDWR | O_NONBLOCK, 0600, &attr);
  if (q == (mqd_t)-1) {
    perror("mq_open");
    return 1;
  }
  printf("%d %d\n", mq_send(q, "low", 4, 1), mq_send(q, "high", 5, 9));
  struct mq_attr now;
  mq_getattr(q, &now);
  printf("%ld %ld %ld %d\n", now.mq_maxmsg, now.mq_msgsize, now.mq_curmsgs,
         (now.mq_flags & O_NONBLOCK) != 0);
  char buffer[32];
  unsigned priority;
  ssize_t n = mq_receive(q, buffer, sizeof buffer, &priority);
  printf("%zd %s %u\n", n, buffer, priority);
  n = mq_receive(q, buffer, sizeof buffer, &priority);
  printf("%zd %s %u\n", n, buffer, priority);
  n = mq_receive(q, buffer, sizeof buffer, 0);
  printf("%zd %d\n", n, errno == EAGAIN);
  printf("%d %d\n", mq_close(q), mq_unlink(name));
  return 0;
}
