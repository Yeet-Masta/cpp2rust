// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <threads.h>
static mtx_t m;
static cnd_t c;
static int ready;
static once_flag of = ONCE_FLAG_INIT;
static thread_local int t = 1;
static tss_t key;
static int d;
static void init(void) { d++; }
static void del(void *p) { d += *(int *)p; }
static int work(void *a) {
  static int v = 4;
  call_once(&of, init);
  mtx_lock(&m);
  while (!ready)
    cnd_wait(&c, &m);
  mtx_unlock(&m);
  tss_set(key, &v);
  t++;
  return *(int *)a + t;
}
int main(void) {
  thrd_t h;
  int a = 40, r;
  mtx_init(&m, mtx_plain);
  cnd_init(&c);
  tss_create(&key, del);
  call_once(&of, init);
  if (thrd_create(&h, work, &a) != thrd_success)
    return 1;
  mtx_lock(&m);
  ready = 1;
  cnd_broadcast(&c);
  mtx_unlock(&m);
  thrd_join(h, &r);
  printf("%d %d %d\n", r, t, d);
  thrd_yield();
  thrd_sleep(&(struct timespec){.tv_nsec = 1000}, NULL);
  mtx_destroy(&m);
  cnd_destroy(&c);
  printf("%d\n", thrd_equal(thrd_current(), thrd_current()) != 0);
  return 0;
}
