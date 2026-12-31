// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <aio.h>
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static volatile int got;
static void h(int s, siginfo_t *i, void *c) { got = i->si_value.sival_int; }
static volatile int done;
static void f(union sigval v) { done = v.sival_int; }
int main(void) {
  char name[] = "/tmp/cpp2rust-aio-XXXXXX";
  int fd = mkstemp(name);
  unlink(name);
  struct aiocb a;
  memset(&a, 0, sizeof a);
  char text[] = "0123456789";
  a.aio_fildes = fd;
  a.aio_buf = text;
  a.aio_nbytes = 10;
  a.aio_offset = 3;
  a.aio_sigevent.sigev_notify = SIGEV_NONE;
  printf("%d\n", aio_write(&a));
  const struct aiocb *list[1] = {&a};
  while (aio_error(&a) == EINPROGRESS)
    aio_suspend(list, 1, NULL);
  printf("%d %zd\n", aio_error(&a), aio_return(&a));
  struct sigaction s = {0};
  s.sa_sigaction = h;
  s.sa_flags = SA_SIGINFO;
  sigaction(SIGUSR1, &s, NULL);
  char b[5] = {0};
  a.aio_buf = b;
  a.aio_nbytes = 4;
  a.aio_offset = 5;
  a.aio_sigevent.sigev_notify = SIGEV_SIGNAL;
  a.aio_sigevent.sigev_signo = SIGUSR1;
  a.aio_sigevent.sigev_value.sival_int = 77;
  printf("%d\n", aio_read(&a));
  while (!got)
    usleep(1000);
  printf("%d %zd %s\n", got, aio_return(&a), b);
  a.aio_sigevent.sigev_notify = SIGEV_THREAD;
  a.aio_sigevent.sigev_notify_function = f;
  a.aio_sigevent.sigev_notify_attributes = NULL;
  a.aio_sigevent.sigev_value.sival_int = 78;
  aio_read(&a);
  while (!done)
    usleep(1000);
  printf("%d\n", done);
  char c[2][3] = {{0}};
  struct aiocb x[2];
  memset(x, 0, sizeof x);
  struct aiocb *l[3] = {&x[0], NULL, &x[1]};
  for (int i = 0; i < 2; ++i) {
    x[i].aio_fildes = fd;
    x[i].aio_buf = c[i];
    x[i].aio_nbytes = 2;
    x[i].aio_offset = 3 + 4 * i;
    x[i].aio_lio_opcode = LIO_READ;
    x[i].aio_sigevent.sigev_notify = SIGEV_NONE;
  }
  printf("%d\n", lio_listio(LIO_WAIT, l, 3, NULL));
  printf("%s %s\n", c[0], c[1]);
  x[0].aio_fildes = 900;
  printf("%d\n", lio_listio(LIO_WAIT, l, 3, NULL));
  printf("%d\n", aio_error(&x[0]) == EBADF);
  return 0;
}
