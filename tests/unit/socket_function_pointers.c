// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions with a transparent union that are called through pointers.

#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>
static int (*do_bind)(int, const struct sockaddr *, socklen_t) = bind;
static int (*do_connect)(int, const struct sockaddr *, socklen_t) = connect;
static int (*do_name)(int, struct sockaddr *, socklen_t *) = getsockname;
int main(void) {
  struct sockaddr_un a;
  memset(&a, 0, sizeof a);
  a.sun_family = AF_UNIX;
  strcpy(a.sun_path, "/tmp/cpp2rust-pointers.sock");
  unlink(a.sun_path);
  int s = socket(AF_UNIX, SOCK_STREAM, 0);
  printf("%d\n", do_bind(s, (struct sockaddr *)&a, sizeof a));
  printf("%d\n", listen(s, 1));
  int c = socket(AF_UNIX, SOCK_STREAM, 0);
  printf("%d\n", do_connect(c, (struct sockaddr *)&a, sizeof a));
  struct sockaddr_un b;
  socklen_t n = sizeof b;
  printf("%d\n", do_name(s, (struct sockaddr *)&b, &n));
  printf("%s\n", b.sun_path);
  close(c);
  close(s);
  unlink(a.sun_path);
  return 0;
}
