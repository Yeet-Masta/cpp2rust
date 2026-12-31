// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <setjmp.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static jmp_buf env;
static sigjmp_buf senv;
static void deep(int n) {
  if (n == 0)
    longjmp(env, 7);
  deep(n - 1);
}
static int simple(void) {
  int r = setjmp(env);
  if (r)
    return r + 100;
  deep(5);
  return 0;
}
static int counted(void) {
  volatile int count = 0;
  switch (setjmp(env)) {
  case 0:
    puts("zero");
    break;
  case 1:
    puts("one");
    break;
  default:
    puts("more");
    break;
  }
  if (count < 3) {
    int c = count;
    count = c + 1;
    longjmp(env, c);
  }
  return count;
}
static int in_loop(void) {
  int total = 0;
  for (volatile int i = 0; i < 4; i++) {
    if (setjmp(env) == 0) {
      if (i % 2)
        longjmp(env, 1);
      total += 10;
    } else {
      total += 1;
      continue;
    }
    total += 100;
  }
  return total;
}
struct error {
  jmp_buf buf;
  const char *msg;
};
static void fail(struct error *e, const char *m) {
  e->msg = m;
  longjmp(e->buf, 1);
}
static int parse(struct error *e, const char *s) {
  int v = 0;
  if (!*s)
    fail(e, "empty");
  while (*s) {
    if (*s < '0' || *s > '9')
      fail(e, "digit");
    v = v * 10 + (*s++ - '0');
  }
  return v;
}
static int nested(const char *s) {
  struct error outer, inner;
  if (setjmp(outer.buf)) {
    printf("outer %s\n", outer.msg);
    return -1;
  }
  if (!setjmp(inner.buf)) {
    int v = parse(&inner, s);
    printf("value %d\n", v);
    return v;
  }
  printf("inner %s\n", inner.msg);
  fail(&outer, "again");
  return 0;
}
static void handler(int s) { siglongjmp(senv, s); }
static int from_signal(void) {
  signal(SIGUSR1, handler);
  int s = sigsetjmp(senv, 1);
  if (s == 0) {
    raise(SIGUSR1);
    return -1;
  }
  sigset_t set;
  sigprocmask(SIG_BLOCK, NULL, &set);
  return s == SIGUSR1 && !sigismember(&set, SIGUSR1);
}
static int loops(void) {
  while (setjmp(env) < 3) {
    static int n;
    longjmp(env, ++n);
  }
  return 9;
}
static void none(void) {
  if (setjmp(env)) {
    puts("back");
    return;
  }
  longjmp(env, 0);
}
int main(void) {
  printf("%d\n", simple());
  printf("%d\n", counted());
  printf("%d\n", in_loop());
  nested("12");
  nested("");
  nested("1x");
  printf("%d\n", from_signal());
  printf("%d\n", loops());
  none();
  if (setjmp(env))
    exit(0);
  deep(2);
}
