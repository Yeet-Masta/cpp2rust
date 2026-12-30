// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/statvfs.h>
#include <sys/types.h>
#include <unistd.h>
int main(void) {
  char dir[64];
  snprintf(dir, sizeof dir, "/tmp/cpp2rust_posix_%d", (int)getpid());
  mkdir(dir, 0755);
  printf("%d\n", chdir(dir));
  char cwd[256];
  getcwd(cwd, sizeof cwd);
  printf("%d %d\n", strcmp(cwd, dir),
         getcwd(cwd, 3) == NULL && errno == ERANGE);
  char *own = getcwd(NULL, 0);
  printf("%d\n", strcmp(own, dir));
  free(own);
  int fd = open("a", O_CREAT | O_RDWR | O_TRUNC, 0644);
  write(fd, "hello world", 11);
  int copy = dup(fd);
  printf("%d %d\n", copy != fd, (int)write(copy, "!", 1));
  close(copy);
  printf("%d\n", fsync(fd));
  close(fd);
  unlink("b");
  unlink("s");
  unlink("p");
  printf("%d %d %d\n", link("a", "b"), symlink("a", "s"),
         symlink("a", "s") == -1 && errno == EEXIST);
  char buf[64];
  ssize_t n = readlink("s", buf, sizeof buf);
  buf[n] = 0;
  printf("%s %d %d\n", buf, (int)n, (int)readlink("a", buf, 4));
  struct stat st, ln;
  stat("s", &st);
  lstat("s", &ln);
  printf("%d %d %d %d\n", S_ISREG(st.st_mode), S_ISLNK(ln.st_mode),
         (int)st.st_nlink, (int)st.st_size);
  printf("%d ", truncate("a", 5));
  stat("a", &st);
  printf("%d\n", (int)st.st_size);
  printf("%d ", chmod("a", 0600));
  stat("a", &st);
  printf("%o\n", st.st_mode & 0777);
  struct timespec t[2] = {{100, 5}, {200, 123456789}};
  printf("%d ", utimensat(AT_FDCWD, "a", t, 0));
  stat("a", &st);
  printf("%ld %ld %ld %ld\n", (long)st.st_mtime, (long)st.st_mtim.tv_nsec,
         (long)st.st_atime, (long)st.st_atim.tv_nsec);
  st.st_mtim.tv_nsec = 7;
  st.st_mtim.tv_sec++;
  struct timespec *pt = &st.st_mtim;
  printf("%ld %ld\n", (long)pt->tv_nsec, (long)pt->tv_sec);
  printf("%d %d %d\n", access("a", R_OK), access("zz", F_OK), errno == ENOENT);
  printf("%d ", mkfifo("p", 0600));
  lstat("p", &st);
  printf("%d\n", S_ISFIFO(st.st_mode));
  printf("%d %d %d\n", getpid() > 0, getppid() >= 0, getuid() == geteuid());
  unlink("a");
  unlink("b");
  unlink("s");
  unlink("p");
  chdir("/");
  printf("%d %d\n", rmdir(dir), chdir(dir));
  struct statvfs v;
  printf("%d %d %d\n", statvfs("/", &v), v.f_blocks > 0, v.f_frsize > 0);
  umask(022);
  printf("%o\n", umask(022));
}
