// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <sys/un.h>
#include <unistd.h>
static void send_fd(int s, int fd) {
  struct msghdr m = {0};
  char c = '!';
  struct iovec v = {&c, 1};
  union {
    char b[CMSG_SPACE(sizeof(int))];
    struct cmsghdr a;
  } u;
  memset(&u, 0, sizeof u);
  m.msg_iov = &v;
  m.msg_iovlen = 1;
  m.msg_control = u.b;
  m.msg_controllen = sizeof u.b;
  struct cmsghdr *h = CMSG_FIRSTHDR(&m);
  h->cmsg_level = SOL_SOCKET;
  h->cmsg_type = SCM_RIGHTS;
  h->cmsg_len = CMSG_LEN(sizeof(int));
  memcpy(CMSG_DATA(h), &fd, sizeof(int));
  ssize_t n = sendmsg(s, &m, 0);
  printf("%zd\n", n);
}
static int receive_fd(int s) {
  struct msghdr m;
  memset(&m, 0, sizeof m);
  char b[8];
  struct iovec v = {b, sizeof b};
  char control[128];
  m.msg_iov = &v;
  m.msg_iovlen = 1;
  m.msg_control = control;
  m.msg_controllen = sizeof control;
  ssize_t n = recvmsg(s, &m, 0);
  printf("%zd %c %zu\n", n, b[0], (size_t)m.msg_controllen);
  int fd = -1;
  for (struct cmsghdr *h = CMSG_FIRSTHDR(&m); h; h = CMSG_NXTHDR(&m, h)) {
    if (h->cmsg_level == SOL_SOCKET && h->cmsg_type == SCM_RIGHTS)
      memcpy(&fd, CMSG_DATA(h), sizeof fd);
  }
  return fd;
}
int main(void) {
  int s[2], p[2];
  socketpair(AF_UNIX, SOCK_STREAM, 0, s);
  pipe(p);
  send_fd(s[0], p[1]);
  int fd = receive_fd(s[1]);
  printf("%d\n", fd != p[1] && fd >= 0);
  close(p[1]);
  write(fd, "sent", 4);
  close(fd);
  char b[8] = {0};
  read(p[0], b, 8);
  printf("%s\n", b);
  close(s[0]);
  close(s[1]);

  int d = socket(AF_UNIX, SOCK_DGRAM, 0), e = socket(AF_UNIX, SOCK_DGRAM, 0);
  struct sockaddr_un a = {AF_UNIX, "/tmp/cpp2rust-msg-a"},
                     c = {AF_UNIX, "/tmp/cpp2rust-msg-b"}, from;
  unlink(a.sun_path);
  unlink(c.sun_path);
  bind(d, (struct sockaddr *)&a, sizeof a);
  bind(e, (struct sockaddr *)&c, sizeof c);
  struct iovec v[2] = {{"scat", 4}, {"ter", 3}};
  struct msghdr m = {0};
  m.msg_name = &c;
  m.msg_namelen = sizeof c;
  m.msg_iov = v;
  m.msg_iovlen = 2;
  printf("%zd\n", sendmsg(d, &m, 0));
  char x[3], y[3];
  struct iovec w[2] = {{x, 3}, {y, 2}};
  m.msg_name = &from;
  m.msg_namelen = sizeof from;
  m.msg_iov = w;
  ssize_t n = recvmsg(e, &m, 0);
  printf("%zd %.3s %.2s %d %s\n", n, x, y, (m.msg_flags & MSG_TRUNC) != 0,
         from.sun_path);
  struct mmsghdr mm[2];
  memset(mm, 0, sizeof mm);
  struct iovec o[2] = {{"one", 3}, {"four", 4}};
  for (int i = 0; i < 2; ++i) {
    mm[i].msg_hdr.msg_name = &c;
    mm[i].msg_hdr.msg_namelen = sizeof c;
    mm[i].msg_hdr.msg_iov = &o[i];
    mm[i].msg_hdr.msg_iovlen = 1;
  }
  int r = sendmmsg(d, mm, 2, 0);
  printf("%d %u %u\n", r, mm[0].msg_len, mm[1].msg_len);
  char q[2][8] = {{0}};
  for (int i = 0; i < 2; ++i) {
    mm[i].msg_hdr.msg_name = NULL;
    mm[i].msg_hdr.msg_namelen = 0;
    o[i].iov_base = q[i];
    o[i].iov_len = 8;
  }
  r = recvmmsg(e, mm, 2, 0, NULL);
  printf("%d %u %u %s %s\n", r, mm[0].msg_len, mm[1].msg_len, q[0], q[1]);
  m.msg_iov = w;
  r = recvmsg(e, &m, MSG_DONTWAIT);
  printf("%d %d\n", r, errno == EAGAIN);
  close(d);
  close(e);
  unlink(a.sun_path);
  unlink(c.sun_path);
  return 0;
}
