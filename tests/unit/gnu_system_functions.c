// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// GNU functions for errors, large files, the kernel, signals and threads.
#define _GNU_SOURCE
#include <dirent.h>
#include <dlfcn.h>
#include <errno.h>
#include <error.h>
#include <execinfo.h>
#include <fcntl.h>
#include <glob.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include <unistd.h>
static volatile int count, value;
static void once(int sig) { count += sig; }
static void info(int sig, siginfo_t *i, void *c) {
  (void)sig;
  (void)c;
  value = i->si_value.sival_int;
}
static void name(void) { fputs("prog: ", stderr); }
static int dots(const struct dirent *e) { return e->d_name[0] != '.'; }
static void *masked(void *arg) {
  sigset_t s;
  pthread_sigmask(SIG_BLOCK, NULL, &s);
  cpu_set_t c;
  sched_getaffinity(0, sizeof c, &c);
  *(int *)arg = sigismember(&s, SIGUSR2) * 10 + CPU_COUNT(&c);
  return NULL;
}
int main(void) {
  dup2(1, 2);
  error_print_progname = name;
  error(0, 0, "plain %d", 5);
  error(0, ENOENT, "with errno");
  error_at_line(0, 0, "file.c", 12, "at %s", "line");
  error_one_per_line = 1;
  error_at_line(0, 0, "file.c", 12, "once");
  error_at_line(0, 0, "file.c", 12, "twice");
  printf("%u\n", error_message_count);
  fflush(stdout);
  /* large files */
  char dir[] = "/tmp/dgXXXXXX";
  mkdtemp(dir);
  char path[64];
  snprintf(path, 64, "%s/a.txt", dir);
  FILE *f = fopen64(path, "w");
  fputs("hello", f);
  fseeko64(f, 1, SEEK_SET);
  printf("%ld\n", (long)ftello64(f));
  fpos64_t pos;
  fgetpos64(f, &pos);
  fputs("E", f);
  fsetpos64(f, &pos);
  fputs("e", f);
  fclose(f);
  snprintf(path, 64, "%s/b.txt", dir);
  int fd = open64(path, O_RDWR | O_CREAT, 0600);
  pwrite64(fd, "xyz", 3, 2);
  printf("%ld\n", (long)lseek64(fd, 0, SEEK_END));
  struct stat64 st;
  fstat64(fd, &st);
  printf("%ld %d\n", (long)st.st_size, fcntl64(fd, F_GETFD));
  char one[3] = "", two[3] = "";
  struct iovec v[2] = {{one, 2}, {two, 2}};
  printf("%zd %d%d %.2s\n", preadv2(fd, v, 2, 1, 0), one[0], one[1] == 'x',
         two);
  struct iovec w[1] = {{"!!", 2}};
  printf("%zd\n", pwritev2(fd, w, 1, 0, 0));
  close(fd);
  DIR *d = opendir(dir);
  int n = 0;
  struct dirent64 *e;
  while ((e = readdir64(d)))
    ++n;
  closedir(d);
  printf("%d\n", n);
  struct dirent **list;
  int root = open("/tmp", O_RDONLY | O_DIRECTORY);
  n = scandirat(root, dir + 5, &list, dots, alphasort);
  for (int i = 0; i < n; ++i) {
    printf("%s ", list[i]->d_name);
    free(list[i]);
  }
  free(list);
  close(root);
  snprintf(path, 64, "%s/*.txt", dir);
  glob64_t g;
  printf("%d ", glob64(path, 0, NULL, &g));
  printf("%zu\n", g.gl_pathc);
  globfree64(&g);
  snprintf(path, 64, "%s/a.txt", dir);
  f = fopen(path, "r");
  char line[10];
  puts(fgets_unlocked(line, 10, f));
  printf("%d %d %d\n", fgetc(f), feof_unlocked(f) != 0, ferror_unlocked(f));
  clearerr_unlocked(f);
  printf("%d\n", feof(f));
  fclose(f);
  unlink(path);
  snprintf(path, 64, "%s/b.txt", dir);
  unlink(path);
  rmdir(dir);
  /* the kernel */
  printf("%d %d\n", syscall(SYS_getpid) == getpid(), syscall(SYS_gettid) > 0);
  char text[16] = "";
  int p[2];
  pipe(p);
  printf("%ld ", syscall(SYS_write, p[1], "data", 4));
  printf("%ld %s\n", syscall(SYS_read, p[0], text, 15), text);
  printf("%ld %d\n", syscall(SYS_close, 999), errno == EBADF);
  struct epoll_event ev = {.events = EPOLLIN, .data.fd = p[0]}, got[4];
  int ep = epoll_create1(0);
  epoll_ctl(ep, EPOLL_CTL_ADD, p[0], &ev);
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGUSR1);
  printf("%d ", epoll_pwait(ep, got, 4, 0, &set));
  write(p[1], "x", 1);
  printf("%d %d\n", epoll_pwait(ep, got, 4, -1, &set), got[0].data.fd == p[0]);
  struct timespec ts = {0, 1000};
  printf("%d\n", epoll_pwait2(ep, got, 4, &ts, NULL));
  close(ep);
  /* signals */
  sysv_signal(SIGUSR1, once);
  raise(SIGUSR1);
  printf("%d %d\n", count == SIGUSR1, signal(SIGUSR1, SIG_IGN) == SIG_DFL);
  ssignal(SIGUSR1, SIG_DFL);
  struct sigaction act = {.sa_sigaction = info, .sa_flags = SA_SIGINFO};
  sigaction(SIGUSR2, &act, NULL);
  union sigval sv = {.sival_int = 42};
  printf("%d ", pthread_sigqueue(pthread_self(), SIGUSR2, sv));
  printf("%d\n", value);
  /* attributes */
  pthread_attr_t attr;
  pthread_attr_init(&attr);
  cpu_set_t cpus, back;
  CPU_ZERO(&cpus);
  sched_getaffinity(0, sizeof cpus, &cpus);
  int cpu = 0;
  while (!CPU_ISSET(cpu, &cpus))
    ++cpu;
  CPU_ZERO(&cpus);
  CPU_SET(cpu, &cpus);
  printf("%d ", pthread_attr_setaffinity_np(&attr, sizeof cpus, &cpus));
  pthread_attr_getaffinity_np(&attr, sizeof back, &back);
  printf("%d\n", CPU_EQUAL(&cpus, &back));
  sigemptyset(&set);
  sigaddset(&set, SIGUSR2);
  sigset_t mask;
  printf("%d ", pthread_attr_getsigmask_np(&attr, &mask) ==
                    PTHREAD_ATTR_NO_SIGMASK_NP);
  pthread_attr_setsigmask_np(&attr, &set);
  printf("%d %d\n", pthread_attr_getsigmask_np(&attr, &mask),
         sigismember(&mask, SIGUSR2));
  pthread_t t;
  int result = 0;
  pthread_create(&t, &attr, masked, &result);
  pthread_join(t, NULL);
  printf("%d\n", result);
  pthread_attr_destroy(&attr);
  void *frames[8];
  printf("%d\n", backtrace(frames, 8) >= 0);
  char **names = backtrace_symbols(frames, 0);
  printf("%d\n", names != NULL);
  free(names);
  printf("%d ", dlopen("libno-such.so", RTLD_NOW) == NULL);
  char *message = dlerror();
  printf("%d %d\n",
         strncmp(message, "libno-such.so: cannot open shared object file", 45),
         dlerror() == NULL);
}
