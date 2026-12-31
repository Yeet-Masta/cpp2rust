// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The requests of ioctl for pipes and terminals.

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <termios.h>
#include <unistd.h>
int main(void) {
  int fds[2], n = -1;
  if (pipe(fds))
    return 1;
  write(fds[1], "hello", 5);
  printf("%d ", ioctl(fds[0], FIONREAD, &n));
  printf("%d\n", n);
  int on = 1;
  printf("%d ", ioctl(fds[0], FIONBIO, &on));
  printf("%d\n", (fcntl(fds[0], F_GETFL) & O_NONBLOCK) != 0);
  struct winsize ws;
  memset(&ws, 0, sizeof ws);
  int r = ioctl(fds[0], TIOCGWINSZ, &ws);
  printf("%d %d %d\n", r, r < 0 && errno == ENOTTY, ws.ws_row);
  errno = 0;
  r = ioctl(fds[0], 0, &n);
  printf("%d %d\n", r, errno == ENOTTY);
  r = ioctl(fds[0], FIOCLEX);
  printf("%d %d\n", r, fcntl(fds[0], F_GETFD) & FD_CLOEXEC);
  close(fds[0]);
  close(fds[1]);
  return 0;
}
