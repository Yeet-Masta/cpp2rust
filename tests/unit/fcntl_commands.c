// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Copies of descriptors, their flags, and locks of files.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
int main(void) {
  int fd = open("cpp2rust_fcntl.tmp", O_RDWR | O_CREAT | O_TRUNC, 0600);
  if (fd < 0)
    return 1;
  int d = fcntl(fd, F_DUPFD, 50);
  printf("%d %d\n", d >= 50, fcntl(d, F_GETFD));
  int e = fcntl(fd, F_DUPFD_CLOEXEC, 0);
  printf("%d %d\n", e > fd, fcntl(e, F_GETFD));
  int f = dup(fd);
  printf("%d\n", fcntl(f, F_GETFD));
  printf("%zd\n", write(d, "shared", 6));
  printf("%ld\n", (long)lseek(fd, 0, SEEK_CUR));
  struct flock l;
  memset(&l, 0, sizeof l);
  l.l_type = F_WRLCK;
  l.l_whence = SEEK_SET;
  l.l_len = 3;
  printf("%d\n", fcntl(fd, F_SETLK, &l));
  l.l_type = F_RDLCK;
  printf("%d %d\n", fcntl(fd, F_GETLK, &l), l.l_type == F_UNLCK);
  struct flock u = {.l_type = F_UNLCK, .l_whence = SEEK_SET};
  printf("%d\n", fcntl(fd, F_SETLKW, &u));
  printf("%d %d\n", dup2(fd, fd) == fd, fcntl(fd, F_DUPFD, -1));
  close(d);
  close(e);
  close(f);
  close(fd);
  unlink("cpp2rust_fcntl.tmp");
  return 0;
}
