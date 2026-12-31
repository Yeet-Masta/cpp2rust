// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <dirent.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>
static void done(int status, void *arg) {
  printf("exit %d %s\n", status, (char *)arg);
  fflush(stdout);
}
int main(void) {
  DIR *d = opendir("/");
  struct stat a, b;
  fstat(dirfd(d), &a);
  stat("/", &b);
  printf("%d\n", a.st_ino == b.st_ino);
  closedir(d);
  size_t page = sysconf(_SC_PAGESIZE);
  char *m =
      mmap(0, page, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  strcpy(m, "hello");
  m = mremap(m, page, 3 * page, MREMAP_MAYMOVE);
  m[2 * page] = 'x';
  printf("%s %c\n", m, m[2 * page]);
  printf("%d\n", posix_madvise(m, page, POSIX_MADV_WILLNEED));
  munmap(m, 3 * page);
  char state[128];
  char *old = initstate(1, state, sizeof state);
  long r1 = random(), r2 = random();
  setstate(old);
  random();
  setstate(state);
  srandom(1);
  printf("%d %d\n", random() == r1, random() == r2);
  char word[] = "secret";
  memfrob(word, 6);
  memfrob(word, 6);
  printf("%s %td\n", word, (char *)rawmemchr(word, 'r') - word);
  fflush(stdout);
  pid_t pid = fork();
  if (!pid) {
    int fd = open("/bin/echo", O_RDONLY);
    char *args[] = {"echo", "from", "fexecve", 0}, *env[] = {"A=1", 0};
    fexecve(fd, args, env);
    _exit(9);
  }
  int status;
  waitpid(pid, &status, 0);
  printf("%d\n", WEXITSTATUS(status));
  on_exit(done, "bye");
  exit(0);
}
