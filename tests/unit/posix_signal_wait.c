// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/select.h>
#include <sys/signalfd.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static volatile sig_atomic_t count;
static void on_signal(int s) { count += s; }
static int object = 7;
static void on_info(int s, siginfo_t *i, void *c) {
  count = i->si_value.sival_ptr == &object ? *(int *)i->si_value.sival_ptr : -1;
}

static void queued(void) {
  sigset_t set, old;
  sigemptyset(&set);
  sigaddset(&set, SIGUSR1);
  sigaddset(&set, SIGRTMIN);
  sigprocmask(SIG_BLOCK, &set, &old);
  siginfo_t i;
  union sigval v;
  v.sival_int = 42;
  printf("%d\n", sigqueue(getpid(), SIGRTMIN, v));
  v.sival_int = 43;
  sigqueue(getpid(), SIGRTMIN, v);
  int r = sigwaitinfo(&set, &i);
  printf("%d %d %d %d\n", r == SIGRTMIN, i.si_value.sival_int,
         i.si_code == SI_QUEUE, i.si_pid == getpid());
  struct timespec t = {1, 0};
  r = sigtimedwait(&set, &i, &t);
  printf("%d %d\n", r == SIGRTMIN, i.si_value.sival_int);
  t.tv_sec = 0;
  r = sigtimedwait(&set, &i, &t);
  printf("%d %d\n", r, errno == EAGAIN);
  kill(getpid(), SIGUSR1);
  r = sigtimedwait(&set, NULL, &t);
  printf("%d\n", r == SIGUSR1);
  struct sigaction a = {0};
  a.sa_sigaction = on_info;
  a.sa_flags = SA_SIGINFO;
  sigaction(SIGUSR2, &a, NULL);
  v.sival_ptr = &object;
  sigqueue(getpid(), SIGUSR2, v);
  printf("pointer %d\n", (int)count);
  sigprocmask(SIG_SETMASK, &old, NULL);
}

static void atomically(void) {
  sigset_t set, none;
  sigemptyset(&none);
  sigemptyset(&set);
  sigaddset(&set, SIGUSR1);
  sigprocmask(SIG_BLOCK, &set, NULL);
  struct sigaction a = {0};
  a.sa_handler = on_signal;
  sigaction(SIGUSR1, &a, NULL);
  count = 0;
  kill(getpid(), SIGUSR1);
  struct timespec t = {5, 0};
  int r = ppoll(NULL, 0, &t, &none);
  printf("ppoll %d %d %d\n", r, errno == EINTR, count == SIGUSR1);
  kill(getpid(), SIGUSR1);
  r = pselect(0, NULL, NULL, NULL, NULL, &none);
  printf("pselect %d %d %d\n", r, errno == EINTR, count == 2 * SIGUSR1);
  int p[2];
  pipe(p);
  write(p[1], "x", 1);
  fd_set s;
  memset(&s, 0, sizeof s);
  FD_SET(p[0], &s);
  r = pselect(p[0] + 1, &s, NULL, NULL, &t, NULL);
  printf("pselect %d %d %zu\n", r, FD_ISSET(p[0], &s) != 0, sizeof s);
  struct pollfd f[2] = {{p[0], POLLIN, 0}, {-1, POLLIN, 0}};
  r = ppoll(f, 2, NULL, NULL);
  printf("ppoll %d %d %d\n", r, f[0].revents == POLLIN, f[1].revents);
  int e = signalfd(-1, &set, SFD_CLOEXEC);
  kill(getpid(), SIGUSR1);
  struct signalfd_siginfo si;
  ssize_t n = read(e, &si, sizeof si);
  printf("signalfd %zd %d %d\n", n, si.ssi_signo == SIGUSR1,
         si.ssi_pid == (unsigned)getpid());
  close(e);
}

static void children(void) {
  pid_t p = fork();
  if (p == 0)
    _exit(9);
  siginfo_t i;
  int r = waitid(P_PID, p, &i, WEXITED | WNOWAIT);
  printf("waitid %d %d %d %d %d\n", r, i.si_pid == p, i.si_status,
         i.si_code == CLD_EXITED, i.si_signo == SIGCHLD);
  r = waitid(P_ALL, 0, &i, WEXITED);
  printf("waitid %d %d\n", r, i.si_pid == p);
  r = waitid(P_ALL, 0, &i, WEXITED);
  printf("waitid %d %d\n", r, errno == ECHILD);
}

static void descriptors(void) {
  errno = 0;
  int r = close(500);
  printf("%d %d\n", r, errno == EBADF);
  errno = 0;
  r = fcntl(-1, F_GETFD);
  printf("%d %d\n", r, errno == EBADF);
  int saved = dup(0);
  close(0);
  int fd = open("/dev/null", O_RDONLY);
  printf("lowest %d\n", fd);
  char c;
  printf("%zd\n", read(0, &c, 1));
  dup2(saved, 0);
  close(saved);
  int s = socket(AF_INET, SOCK_STREAM, 0);
  struct timeval t = {0, 20000};
  printf("%d\n", setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, &t, sizeof t));
  struct linger l = {1, 3}, m;
  setsockopt(s, SOL_SOCKET, SO_LINGER, &l, sizeof l);
  socklen_t n = sizeof m;
  getsockopt(s, SOL_SOCKET, SO_LINGER, &m, &n);
  printf("%d %d %u\n", m.l_onoff, m.l_linger, n);
  int type;
  n = sizeof type;
  getsockopt(s, SOL_SOCKET, SO_TYPE, &type, &n);
  printf("%d\n", type == SOCK_STREAM);
  close(s);
}

static void *kill_main(void *a) {
  usleep(20000);
  kill(getpid(), SIGUSR1);
  usleep(20000);
  write(*(int *)a, "x", 1);
  return NULL;
}

static void restarted(int flags) {
  struct sigaction a = {0};
  a.sa_handler = on_signal;
  a.sa_flags = flags;
  sigaction(SIGUSR1, &a, NULL);
  count = 0;
  pthread_t t;
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGUSR1);
  int s[2];
  socketpair(AF_UNIX, SOCK_STREAM, 0, s);
  sigprocmask(SIG_BLOCK, &set, NULL);
  pthread_create(&t, NULL, kill_main, &s[1]);
  sigprocmask(SIG_UNBLOCK, &set, NULL);
  char c;
  ssize_t n = read(s[0], &c, 1);
  printf("read %zd %d %d\n", n, n < 0 ? errno == EINTR : c, count == SIGUSR1);
  pthread_join(t, NULL);
  close(s[0]);
  close(s[1]);
}

static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t cond = PTHREAD_COND_INITIALIZER;
static int ready;
static void *kill_later(void *a) {
  usleep(20000);
  kill(getpid(), SIGUSR1);
  usleep(30000);
  pthread_mutex_lock(&m);
  printf("during wait %d\n", count == SIGUSR1);
  ready = 1;
  pthread_cond_signal(&cond);
  pthread_mutex_unlock(&m);
  return NULL;
}
static void waiting(void) {
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGUSR1);
  sigprocmask(SIG_BLOCK, &set, NULL);
  pthread_t t;
  pthread_create(&t, NULL, kill_later, NULL);
  sigprocmask(SIG_UNBLOCK, &set, NULL);
  count = 0;
  pthread_mutex_lock(&m);
  while (!ready)
    pthread_cond_wait(&cond, &m);
  pthread_mutex_unlock(&m);
  pthread_join(t, NULL);
}

int main(void) {
  setvbuf(stdout, NULL, _IONBF, 0);
  queued();
  atomically();
  children();
  descriptors();
  restarted(0);
  restarted(SA_RESTART);
  waiting();
  return 0;
}
