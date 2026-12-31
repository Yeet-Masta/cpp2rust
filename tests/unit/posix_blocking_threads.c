// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <poll.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <sys/wait.h>
#include <unistd.h>

static int fds[2];

static void *write_later(void *arg) {
  usleep(20000);
  write(fds[1], arg, strlen(arg));
  return NULL;
}

static void with_writer(void (*f)(void), const char *text) {
  pthread_t t;
  pipe(fds);
  pthread_create(&t, NULL, write_later, (void *)text);
  f();
  pthread_join(t, NULL);
  close(fds[0]);
  close(fds[1]);
}

static void use_read(void) {
  char b[16] = {0};
  ssize_t n = read(fds[0], b, sizeof b);
  printf("read %zd %s\n", n, b);
}

static void use_poll(void) {
  struct pollfd p = {fds[0], POLLIN, 0};
  int n = poll(&p, 1, 5000);
  printf("poll %d %d\n", n, p.revents == POLLIN);
}

static void use_select(void) {
  fd_set s;
  FD_ZERO(&s);
  FD_SET(fds[0], &s);
  struct timeval t = {5, 0};
  int n = select(fds[0] + 1, &s, NULL, NULL, &t);
  printf("select %d %d\n", n, FD_ISSET(fds[0], &s) != 0);
}

static void use_epoll(void) {
  int e = epoll_create1(0);
  struct epoll_event ev = {EPOLLIN, {.fd = fds[0]}}, out;
  epoll_ctl(e, EPOLL_CTL_ADD, fds[0], &ev);
  int n = epoll_wait(e, &out, 1, 5000);
  printf("epoll %d %d\n", n, out.data.fd == fds[0]);
  close(e);
}

static void use_stream(void) {
  FILE *f = fdopen(dup(fds[0]), "r");
  char b[16];
  char *s = fgets(b, sizeof b, f);
  printf("fgets %s", s);
  fclose(f);
}

static void use_readv(void) {
  char a[2], b[8] = {0};
  struct iovec v[2] = {{a, 2}, {b, 7}};
  ssize_t n = readv(fds[0], v, 2);
  printf("readv %zd %.2s %s\n", n, a, b);
}

static int port;

static void *client(void *arg) {
  usleep(20000);
  int s = socket(AF_INET, SOCK_STREAM, 0);
  struct sockaddr_in a = {0};
  a.sin_family = AF_INET;
  a.sin_port = port;
  a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  connect(s, (struct sockaddr *)&a, sizeof a);
  usleep(20000);
  send(s, "ping", 4, 0);
  char b[8] = {0};
  recv(s, b, sizeof b, 0);
  printf("client %s\n", b);
  close(s);
  return NULL;
}

static void sockets(void) {
  int s = socket(AF_INET, SOCK_STREAM, 0);
  struct sockaddr_in a = {0};
  a.sin_family = AF_INET;
  a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  bind(s, (struct sockaddr *)&a, sizeof a);
  listen(s, 1);
  socklen_t n = sizeof a;
  getsockname(s, (struct sockaddr *)&a, &n);
  port = a.sin_port;
  pthread_t t;
  pthread_create(&t, NULL, client, NULL);
  int c = accept(s, NULL, NULL);
  char b[8] = {0};
  recv(c, b, sizeof b, 0);
  printf("server %s\n", b);
  usleep(20000);
  send(c, "pong", 4, 0);
  pthread_join(t, NULL);
  close(c);
  close(s);
}

static void *read_all(void *arg) {
  static char b[4096];
  long total = 0;
  ssize_t n;
  while ((n = read(fds[0], b, sizeof b)) > 0)
    total += n;
  *(long *)arg = total;
  return NULL;
}

static void big_write(void) {
  pthread_t t;
  long total = 0;
  pipe(fds);
  pthread_create(&t, NULL, read_all, &total);
  char *big = calloc(1, 1000000);
  ssize_t n = write(fds[1], big, 1000000);
  close(fds[1]);
  pthread_join(t, NULL);
  printf("write %zd %ld\n", n, total);
  close(fds[0]);
  free(big);
}

static void *tell_child(void *arg) {
  usleep(20000);
  write(*(int *)arg, "x", 1);
  return NULL;
}

static void wait_child(void) {
  pipe(fds);
  pid_t p = fork();
  if (p == 0) {
    char c;
    read(fds[0], &c, 1);
    _exit(5);
  }
  pthread_t t;
  pthread_create(&t, NULL, tell_child, &fds[1]);
  int status;
  waitpid(p, &status, 0);
  pthread_join(t, NULL);
  printf("child %d\n", WEXITSTATUS(status));
  close(fds[0]);
  close(fds[1]);
}

int main(void) {
  setvbuf(stdout, NULL, _IOLBF, 0);
  with_writer(use_read, "abc");
  with_writer(use_poll, "abc");
  with_writer(use_select, "abc");
  with_writer(use_epoll, "abc");
  with_writer(use_stream, "line\n");
  with_writer(use_readv, "abcdef");
  sockets();
  big_write();
  wait_child();
  return 0;
}
