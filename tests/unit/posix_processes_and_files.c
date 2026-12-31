// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Processes, mappings of files, glob and regular expressions.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <glob.h>
#include <regex.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>
static int on_error(const char *path, int e) {
  printf("%s %d\n", path, e == EACCES);
  return 0;
}
static void regexes(void) {
  regex_t r;
  regmatch_t m[3];
  printf("%d\n", regcomp(&r, "([a-z]+)=([0-9]+)", REG_EXTENDED));
  printf("%zu\n", r.re_nsub);
  const char *s = "  key=42; other=7";
  while (regexec(&r, s, 3, m, 0) == 0) {
    printf("[%.*s|%.*s]\n", (int)(m[1].rm_eo - m[1].rm_so), s + m[1].rm_so,
           (int)(m[2].rm_eo - m[2].rm_so), s + m[2].rm_so);
    s += m[0].rm_eo;
  }
  printf("%d\n", regexec(&r, "none", 0, NULL, 0) == REG_NOMATCH);
  regfree(&r);
  char b[64];
  int e = regcomp(&r, "(", REG_EXTENDED);
  size_t n = regerror(e, &r, b, sizeof b);
  printf("%d %s %zu\n", e == REG_EPAREN, b, n);
}
static void maps(void) {
  char name[] = "/tmp/mapXXXXXX";
  int fd = mkstemp(name);
  if (write(fd, "hello world", 11) != 11)
    return;
  char *p = mmap(NULL, 11, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
  printf("%d %.5s\n", p != MAP_FAILED, p);
  p[0] = 'J';
  printf("%d\n", msync(p, 11, MS_SYNC));
  char b[12] = {0};
  printf("%zd %s\n", pread(fd, b, 11, 0), b);
  memcpy(p + 6, "earth", 5);
  printf("%d\n", munmap(p, 11));
  printf("%zd %s\n", pread(fd, b, 11, 0), b);
  const char *q = mmap(NULL, 5, PROT_READ, MAP_PRIVATE, fd, 0);
  printf("%.5s\n", q);
  munmap((void *)q, 5);
  int *a = mmap(NULL, 4096 * 2, PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  for (int i = 0; i < 2048; i++)
    a[i] += i;
  printf("%d %d\n", a[2047], ((unsigned long)a & 4095) == 0);
  printf("%d\n", mprotect(a, 4096, PROT_READ));
  munmap(a, 8192);
  void *f = mmap(NULL, 0, PROT_READ, MAP_PRIVATE, fd, 0);
  printf("%d %d\n", f == MAP_FAILED, errno == EINVAL);
  close(fd);
  unlink(name);
}
static void processes(void) {
  fflush(stdout);
  int st;
  pid_t pid = fork();
  if (pid == 0) {
    char *args[] = {"sh", "-c", "echo $0 $X; exit 3", "zero", NULL};
    setenv("X", "env", 1);
    execvp("sh", args);
    _exit(9);
  }
  printf("%d ", waitpid(pid, &st, 0) == pid);
  printf("%d %d\n", WIFEXITED(st), WEXITSTATUS(st));
  fflush(stdout);
  int p[2];
  if (pipe2(p, O_CLOEXEC))
    return;
  if (fork() == 0) {
    dup2(p[1], 1);
    execl("/bin/echo", "echo", "a", "b", (char *)NULL);
    _exit(9);
  }
  close(p[1]);
  char b[16];
  ssize_t n = read(p[0], b, 16);
  printf("%.*s", (int)n, b);
  wait(&st);
  printf("%d\n", st);
  fflush(stdout);
  close(p[0]);
  if (fork() == 0) {
    char *env[] = {"Y=why", NULL};
    execle("/bin/sh", "sh", "-c", "echo $Y$X", NULL, env);
    _exit(9);
  }
  wait(NULL);
  if (fork() == 0) {
    kill(getpid(), 9);
  }
  wait(&st);
  printf("%d %d\n", WIFSIGNALED(st), WTERMSIG(st));
  printf("%d ", wait(NULL));
  printf("%d\n", errno == ECHILD);
  printf("%d ", execv("/nonexistent", (char *[]){"x", NULL}));
  printf("%d\n", errno == ENOENT);
}
static void globs(void) {
  char dir[] = "/tmp/globXXXXXX";
  if (!mkdtemp(dir))
    return;
  int d = open(dir, O_RDONLY | O_DIRECTORY);
  const char *names[] = {"b.c", "a.c", "x.h"};
  for (int i = 0; i < 3; i++)
    close(openat(d, names[i], O_CREAT | O_WRONLY, 0644));
  struct stat s;
  printf("%d %lld\n", fstatat(d, "a.c", &s, 0), (long long)s.st_size);
  printf("%d ", fstatat(d, "zz", &s, 0));
  printf("%d\n", errno == ENOENT);
  char pat[64];
  snprintf(pat, 64, "%s/*.c", dir);
  glob_t g;
  g.gl_offs = 1;
  printf("%d %zu\n", glob(pat, GLOB_DOOFFS, on_error, &g), g.gl_pathc);
  snprintf(pat, 64, "%s/*.h", dir);
  printf("%d %zu\n", glob(pat, GLOB_APPEND | GLOB_DOOFFS, NULL, &g),
         g.gl_pathc);
  for (size_t i = 0; i < g.gl_pathc; i++)
    printf("%s\n", strrchr(g.gl_pathv[i + 1], '/'));
  printf("%d %d\n", g.gl_pathv[0] == NULL, g.gl_pathv[4] == NULL);
  globfree(&g);
  printf("%d\n", glob("/nonexistent*", 0, NULL, &g) == GLOB_NOMATCH);
  for (int i = 0; i < 3; i++)
    unlinkat(d, names[i], 0);
  close(d);
  printf("%d\n", rmdir(dir));
}
int main(void) {
  regexes();
  maps();
  globs();
  processes();
  return 0;
}
