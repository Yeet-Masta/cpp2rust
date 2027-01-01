// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Semaphores, prctl, shadow passwords, logins, vmsplice and execveat.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <malloc.h>
#include <pthread.h>
#include <shadow.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ipc.h>
#include <sys/mount.h>
#include <sys/prctl.h>
#include <sys/sem.h>
#include <sys/uio.h>
#include <sys/wait.h>
#include <unistd.h>
#include <utmp.h>
#include <utmpx.h>
union semun {
  int val;
  struct semid_ds *buf;
  unsigned short *array;
};
static void semaphores(void) {
  int id = semget(IPC_PRIVATE, 3, 0600);
  union semun u;
  u.val = 5;
  printf("%d", semctl(id, 1, SETVAL, u));
  printf(" %d %d", semctl(id, 1, GETVAL), semctl(id, 0, SETVAL, 2));
  unsigned short v[3];
  u.array = v;
  semctl(id, 0, GETALL, u);
  printf(" %d %d %d", v[0], v[1], v[2]);
  v[2] = 9;
  semctl(id, 0, SETALL, v);
  struct semid_ds d;
  u.buf = &d;
  printf(" %d %lu %o", semctl(id, 0, IPC_STAT, u), (unsigned long)d.sem_nsems,
         d.sem_perm.mode & 0777);
  d.sem_perm.mode = 0640;
  semctl(id, 0, IPC_SET, &d);
  semctl(id, 0, IPC_STAT, &d);
  printf(" %o %d", d.sem_perm.mode & 0777, semctl(id, 2, GETVAL));
  printf(" %d", semctl(id, 0, IPC_RMID));
  printf(" %d %d\n", semctl(id, 0, GETVAL), errno == EINVAL || errno == EIDRM);
}
static void names(void) {
  char n[16];
  printf("%d", prctl(PR_SET_NAME, "my-long-thread-name"));
  prctl(PR_GET_NAME, n);
  printf(" %s", n);
  int s = -1;
  prctl(PR_SET_PDEATHSIG, SIGTERM);
  prctl(PR_GET_PDEATHSIG, &s);
  printf(" %d", s);
  prctl(PR_SET_PDEATHSIG, 0);
  printf(" %d", prctl(PR_GET_DUMPABLE));
  prctl(PR_SET_DUMPABLE, 0, 0, 0, 0);
  printf(" %d", prctl(PR_GET_DUMPABLE, 0, 0, 0, 0));
  prctl(PR_SET_DUMPABLE, 1);
  printf(" %d %d\n", prctl(9999, 0), errno == EINVAL);
}
static void shadows(void) {
  FILE *f = tmpfile();
  struct spwd s = {"joe", "$6$x", 19000, 0, 99999, 7, -1, -1, ~0ul};
  printf("%d\n", putspent(&s, f));
  s.sp_namp = "ann";
  s.sp_pwdp = NULL;
  s.sp_expire = 20000;
  s.sp_flag = 3;
  putspent(&s, f);
  fputs("# c\n\nbad\nold:y:1:2:3\n", f);
  rewind(f);
  char b[200];
  while (fgets(b, 200, f))
    fputs(b, stdout);
  rewind(f);
  struct spwd *e;
  while ((e = fgetspent(f)))
    printf("%s|%s|%ld %ld %ld %ld %ld %ld %lx\n", e->sp_namp, e->sp_pwdp,
           e->sp_lstchg, e->sp_min, e->sp_max, e->sp_warn, e->sp_inact,
           e->sp_expire, e->sp_flag);
  e = sgetspent("x:*:::::::");
  printf("%s %s %ld", e->sp_namp, e->sp_pwdp, e->sp_max);
  printf(" %d\n", sgetspent("x") == NULL);
  fclose(f);
  e = getspnam("root");
  printf("%s %d\n", e ? e->sp_namp : "-", getspnam("nobody-here") == NULL);
  int n = 0;
  setspent();
  while ((e = getspent()))
    n += (int)strlen(e->sp_namp);
  endspent();
  printf("%d\n", n);
}
static void logins(void) {
  char name[] = "/tmp/utmpXXXXXX";
  close(mkstemp(name));
  utmpname(name);
  struct utmp u = {0};
  u.ut_type = USER_PROCESS;
  u.ut_pid = 77;
  strcpy(u.ut_line, "tty1");
  strcpy(u.ut_id, "1");
  strcpy(u.ut_user, "joe");
  u.ut_tv.tv_sec = 1000;
  setutent();
  struct utmp *p = pututline(&u);
  printf("%d %s", p != NULL, p ? p->ut_user : "");
  u.ut_pid = 78;
  strcpy(u.ut_line, "tty2");
  strcpy(u.ut_id, "2");
  strcpy(u.ut_user, "ann");
  pututline(&u);
  struct utmpx *x;
  setutxent();
  while ((x = getutxent()))
    printf(" %s %s %d", x->ut_user, x->ut_line, x->ut_pid);
  setutent();
  struct utmp k = {0};
  strcpy(k.ut_line, "tty2");
  p = getutline(&k);
  printf(" %s", p ? p->ut_user : "-");
  setutent();
  k.ut_type = USER_PROCESS;
  strcpy(k.ut_id, "1");
  p = getutid(&k);
  printf(" %s", p ? p->ut_user : "-");
  struct utmp r, *q;
  setutent();
  printf(" %d %s", getutent_r(&r, &q), q->ut_user);
  printf(" %d", getutent_r(&r, &q));
  printf(" %d %d\n", getutent_r(&r, &q), q == NULL);
  endutent();
  unlink(name);
}
static void *thread(void *a) {
  pthread_attr_t t;
  size_t n;
  int d;
  pthread_getattr_np(pthread_self(), &t);
  pthread_attr_getstacksize(&t, &n);
  pthread_attr_getdetachstate(&t, &d);
  printf("%d %d\n", n > 60000, d == PTHREAD_CREATE_JOINABLE);
  pthread_attr_destroy(&t);
  return a;
}
int main(void) {
  semaphores();
  names();
  shadows();
  logins();
  pthread_t t;
  pthread_create(&t, NULL, thread, NULL);
  pthread_join(t, NULL);
  int p[2];
  pipe(p);
  struct iovec v[2] = {{"abc", 3}, {"defg", 4}};
  printf("%zd", vmsplice(p[1], v, 2, 0));
  char a[3], b[9] = "";
  struct iovec w[2] = {{a, 3}, {b, 8}};
  printf(" %zd", vmsplice(p[0], w, 2, 0));
  printf(" %.3s %s", a, b);
  printf(" %zd %d\n", vmsplice(p[0], w, 2, SPLICE_F_NONBLOCK), errno == EAGAIN);
  printf("%d %d\n", mount("none", "/nowhere/x", "tmpfs", 0, NULL),
         errno == ENOENT);
  struct mallinfo2 m = mallinfo2();
  printf("%d\n", m.arena > 0);
  fflush(stdout);
  if (fork() == 0) {
    char *args[] = {"echo", "from", "execveat", NULL}, *env[] = {NULL};
    execveat(AT_FDCWD, "/bin/echo", args, env, 0);
    _exit(1);
  }
  int s;
  wait(&s);
  int fd = open("/bin/echo", O_PATH);
  if (fork() == 0) {
    char *args[] = {"echo", "by", "fd", NULL}, *env[] = {NULL};
    execveat(fd, "", args, env, AT_EMPTY_PATH);
    _exit(1);
  }
  wait(&s);
  printf("%d\n", s);
  return 0;
}
