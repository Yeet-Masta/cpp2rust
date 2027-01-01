// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions that glibc has and ISO C does not.
#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <pwd.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#include <wchar.h>
#include <wctype.h>

static void numbers(void) {
  static const size_t sizes[] = {8, 32, 64, 128, 256};
  for (int i = 0; i < 5; ++i) {
    struct random_data data = {0};
    _Alignas(8) char state[256], other[64];
    int32_t n;
    printf("%d:", initstate_r(42 + i, state, sizes[i], &data));
    for (int j = 0; j < 70; ++j)
      random_r(&data, &n);
    printf(" %d", n);
    initstate_r(7, other, sizeof other, &data);
    random_r(&data, &n);
    printf(" %d", n);
    setstate_r(state, &data);
    random_r(&data, &n);
    printf(" %d", n);
    srandom_r(0, &data);
    random_r(&data, &n);
    printf(" %d\n", n);
  }
  unsigned short seed[3] = {1, 2, 3};
  seed48(seed);
  printf("%ld", lrand48());
  unsigned short *old = seed48(seed);
  printf(" %d %d %d %ld\n", old[0], old[1], old[2], lrand48());
  char *end;
  printf("%lld %s %llu\n", strtoq("-77x", &end, 10), end,
         strtouq("0xff", NULL, 0));
}
static void on(int s) { printf("signal %d\n", s); }
static void signals(void) {
  sigset_t a, b, c;
  sigemptyset(&a);
  sigemptyset(&b);
  sigaddset(&a, 1);
  sigaddset(&a, 2);
  sigaddset(&b, 2);
  sigaddset(&b, 3);
  printf("%d %d", sigisemptyset(&a), sigandset(&c, &a, &b));
  for (int i = 1; i < 5; ++i)
    printf(" %d", sigismember(&c, i));
  sigorset(&c, &a, &b);
  for (int i = 1; i < 5; ++i)
    printf(" %d", sigismember(&c, i));
  sigemptyset(&c);
  printf(" %d\n", sigisemptyset(&c));
  printf("%d", sigset(SIGUSR1, on) == SIG_DFL);
  raise(SIGUSR1);
  printf("%d\n", sigset(SIGUSR1, SIG_HOLD) == on);
  raise(SIGUSR1);
  puts("held");
  printf("%d\n", sigset(SIGUSR1, on) == SIG_HOLD);
  printf("%d\n", sigset(99, on) == SIG_ERR);
  stack_t s, o;
  printf("%d %d\n", sigaltstack(NULL, &o), 0);
  s.ss_sp = malloc(65536);
  s.ss_size = 65536;
  s.ss_flags = 0;
  printf("%d", sigaltstack(&s, NULL));
  printf(" %d", sigaltstack(NULL, &o));
  printf(" %d %zu %d", o.ss_sp == s.ss_sp, o.ss_size, o.ss_flags);
  s.ss_size = 10;
  printf(" %d %d", sigaltstack(&s, NULL), errno == ENOMEM);
  s.ss_flags = SS_DISABLE;
  printf(" %d\n", sigaltstack(&s, &o));
  fflush(stdout);
  dup2(1, 2);
  siginfo_t info = {0};
  info.si_signo = SIGSEGV;
  info.si_code = SEGV_MAPERR;
  info.si_addr = (void *)0x1234;
  psiginfo(&info, "a");
  info.si_signo = SIGCHLD;
  info.si_code = CLD_EXITED;
  info.si_pid = 5;
  info.si_uid = 6;
  info.si_status = 7;
  psiginfo(&info, NULL);
  info.si_signo = 36;
  info.si_code = SI_QUEUE;
  psiginfo(&info, "");
  info.si_signo = 60;
  info.si_code = 77;
  psiginfo(&info, "b");
  info.si_signo = 80;
  psiginfo(&info, "c");
  info.si_signo = SIGFPE;
  info.si_code = 6;
  info.si_addr = 0;
  psiginfo(&info, "d");
}
static void wide(void) {
  printf("%lc%lc%lc %d\n", towctrans(L'a', wctrans("toupper")),
         towctrans(L'B', wctrans("tolower")), towctrans(L'c', 0),
         wctrans("x") == 0);
  wchar_t w[9];
  *wmempcpy(w, L"abcd", 3) = 0;
  printf("%ls\n", w);
  wchar_t *text;
  size_t size;
  FILE *f = open_wmemstream(&text, &size);
  fputws(L"hello", f);
  fflush(f);
  printf("%ls %zu", text, size);
  fwprintf(f, L" %d %ls", 42, L"xyz");
  putwc_unlocked(L'!', f);
  fclose(f);
  printf(" [%ls] %zu %zu\n", text, size, wcslen(text));
  free(text);
  f = tmpfile();
  fputwc_unlocked(L'q', f);
  fputws_unlocked(L"rs\nt", f);
  rewind(f);
  printf("%lc", getwc_unlocked(f));
  fgetws_unlocked(w, 9, f);
  printf("%ls%lc", w, fgetwc_unlocked(f));
  printf("%d\n", getwc_unlocked(f) == WEOF);
  fclose(f);
}
static void dates(void) {
  char name[] = "/tmp/maskXXXXXX";
  int fd = mkstemp(name);
  dprintf(fd, "%%Y-%%m-%%d %%H:%%M\n%%d.%%m.%%Y\n");
  close(fd);
  unsetenv("DATEMSK");
  printf("%d", getdate("x") == NULL);
  printf(" %d\n", getdate_err);
  setenv("DATEMSK", name, 1);
  setenv("TZ", "UTC", 1);
  struct tm *t = getdate("2031-02-03 04:05");
  printf("%d-%d-%d %d:%d %d\n", t->tm_year, t->tm_mon, t->tm_mday, t->tm_hour,
         t->tm_min, t->tm_wday);
  struct tm r;
  printf("%d %d", getdate_r("3.4.2030", &r), r.tm_year);
  printf(" %d\n", getdate_r("nonsense", &r));
  unlink(name);
}
static void files(void) {
  char dir[] = "/tmp/versXXXXXX";
  mkdtemp(dir);
  chdir(dir);
  const char *names[] = {"f10", "f9", "f1", "f09", "a2.10", "a2.9"};
  for (int i = 0; i < 6; ++i)
    fclose(fopen(names[i], "w"));
  struct dirent **list;
  int n = scandir(".", &list, NULL, versionsort);
  for (int i = 0; i < n; ++i) {
    printf("%s ", list[i]->d_name);
    free(list[i]);
  }
  free(list);
  puts("");
  for (int i = 0; i < 6; ++i)
    unlink(names[i]);
  rmdir(dir);
  struct passwd p = {"joe", "x", 10, 20, "Joe: X", "/home/joe", "/bin/sh"};
  printf("%d\n", putpwent(&p, stdout));
  p.pw_name = "a:b";
  printf("%d %d\n", putpwent(&p, stdout), errno == EINVAL);
  p.pw_name = "+nis";
  p.pw_passwd = NULL;
  p.pw_gecos = NULL;
  putpwent(&p, stdout);
}
int main(void) {
  numbers();
  wide();
  dates();
  files();
  signals();
  return 0;
}
