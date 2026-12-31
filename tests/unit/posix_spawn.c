// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

static int finish(pid_t p) {
  int status;
  waitpid(p, &status, 0);
  return WIFEXITED(status) ? WEXITSTATUS(status) : -WTERMSIG(status);
}

int main(void) {
  setvbuf(stdout, NULL, _IONBF, 0);
  pid_t p;
  char *a1[] = {"sh", "-c", "echo hello $X; exit 3", NULL};
  char *env[] = {"X=from-env", "PATH=/bin:/usr/bin", NULL};
  int r = posix_spawn(&p, "/bin/sh", NULL, NULL, a1, env);
  // The program prints its line before.
  printf("%d\n", finish(p));
  printf("%d\n", r);
  r = posix_spawn(&p, "/nonexistent/file", NULL, NULL, a1, env);
  printf("%d\n", r == ENOENT);
  r = posix_spawnp(&p, "no-such-command-here", NULL, NULL, a1, environ);
  printf("%d\n", r == ENOENT);
  char *a2[] = {"cat", NULL};
  int in[2], out[2];
  pipe2(in, O_CLOEXEC);
  pipe2(out, O_CLOEXEC);
  posix_spawn_file_actions_t f;
  posix_spawn_file_actions_init(&f);
  posix_spawn_file_actions_adddup2(&f, in[0], 0);
  posix_spawn_file_actions_adddup2(&f, out[1], 1);
  posix_spawn_file_actions_addclose(&f, in[1]);
  posix_spawn_file_actions_addopen(&f, 2, "/dev/null", O_WRONLY, 0);
  r = posix_spawnp(&p, "cat", &f, NULL, a2, environ);
  printf("%d\n", r);
  close(in[0]);
  close(out[1]);
  write(in[1], "through cat", 11);
  close(in[1]);
  char b[32] = {0};
  ssize_t n = read(out[0], b, sizeof b);
  printf("%zd %s\n", n, b);
  printf("%d\n", finish(p));
  close(out[0]);
  posix_spawn_file_actions_destroy(&f);

  posix_spawnattr_t at;
  posix_spawnattr_init(&at);
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGTERM);
  signal(SIGTERM, SIG_IGN);
  posix_spawnattr_setsigdefault(&at, &set);
  posix_spawnattr_setpgroup(&at, 0);
  r = posix_spawnattr_setflags(&at,
                               POSIX_SPAWN_SETSIGDEF | POSIX_SPAWN_SETPGROUP);
  short flags;
  posix_spawnattr_getflags(&at, &flags);
  printf("%d %d\n", r, flags);
  char *a3[] = {"sh", "-c", "kill -TERM $$; exit 4", NULL};
  posix_spawn(&p, "/bin/sh", NULL, &at, a3, environ);
  printf("%d\n", finish(p) == -SIGTERM);
  posix_spawn(&p, "/bin/sh", NULL, NULL, a3, environ);
  printf("%d\n", finish(p));
  posix_spawnattr_destroy(&at);

  posix_spawn_file_actions_init(&f);
  posix_spawn_file_actions_addchdir_np(&f, "/");
  char *a4[] = {"pwd", NULL};
  posix_spawnp(&p, "pwd", &f, NULL, a4, environ);
  printf("%d\n", finish(p));
  posix_spawn_file_actions_addopen(&f, 0, "/nonexistent", O_RDONLY, 0);
  r = posix_spawnp(&p, "pwd", &f, NULL, a4, environ);
  printf("%d\n", r == ENOENT);
  r = posix_spawn_file_actions_addclose(&f, -1);
  printf("%d\n", r == EBADF);
  posix_spawn_file_actions_destroy(&f);
  return 0;
}
