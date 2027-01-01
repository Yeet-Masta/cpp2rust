// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
struct fg {
  unsigned char jointype;
  unsigned isX : 3;
  unsigned y : 5;
  int *q;
};
struct item {
  struct fg fg;
  short s;
};
typedef void (*syscall_ptr)(void);
static struct sys {
  const char *name;
  syscall_ptr cur;
} table[] = {{"fcntl", (syscall_ptr)fcntl},
             {"mremap", (syscall_ptr)mremap},
             {"ioctl", (syscall_ptr)ioctl},
             {"open", (syscall_ptr)open},
             {"close", (syscall_ptr)close}};
#define osFcntl ((int (*)(int, int, ...))table[0].cur)
#define osMremap ((void *(*)(void *, size_t, size_t, int, ...))table[1].cur)
#define osIoctl ((int (*)(int, unsigned long, ...))table[2].cur)
#define osOpen ((int (*)(const char *, int, ...))table[3].cur)
#define osClose ((int (*)(int))table[4].cur)
int main(void) {
  struct item it[3];
  memset(it, 0, sizeof it);
  it[1].fg.jointype = 4;
  it[2].s = 1;
  it[2].fg.jointype |= it[1].fg.jointype;
  it[0].fg.jointype |= it[1].fg.jointype |= 3;
  it[0].fg.isX |= it[1].fg.y = 9;
  it[2].s += it[1].s -= 70000;
  printf("%d %d %d %d %d %d %d\n", it[0].fg.jointype, it[1].fg.jointype,
         it[2].fg.jointype, it[0].fg.isX, it[1].fg.y, it[2].s, it[1].s);
  unsigned char all = 0;
  all |= it[0].fg.jointype = it[1].fg.jointype;
  int k = 0;
  k += it[0].s = it[2].s;
  k |= it[0].fg.isX = 6;
  printf("%d %d %d\n", all, k, it[0].fg.isX);
  int fd = osOpen("/dev/null", O_RDWR);
  int fl = osFcntl(fd, F_GETFL);
  printf("%d\n", fl & O_ACCMODE);
  printf("%d\n", osFcntl(fd, F_SETFD, FD_CLOEXEC));
  printf("%d\n", osFcntl(fd, F_GETFD));
  int n = 0;
  printf("%d\n", osIoctl(fd, FIONREAD, &n) < 0);
  printf("%d\n", osClose(fd));
  char *m =
      mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  m[5] = 'q';
  m = osMremap(m, 4096, 8192, MREMAP_MAYMOVE);
  m[8000] = 1;
  printf("%c\n", m[5]);
  munmap(m, 8192);
  return 0;
}
