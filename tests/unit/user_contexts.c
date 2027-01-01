// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Coroutines, generators and threads of control with <ucontext.h>.
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <ucontext.h>
static ucontext_t main_context, a, b, loop;
static __thread int local = 5;
static void first(void) {
  puts("a1");
  local = 6;
  swapcontext(&a, &b);
  printf("a2 %d\n", local);
  swapcontext(&a, &b);
  puts("a3");
}
static void second(int x, int y) {
  printf("b1 %d %d %d\n", x, y, local);
  local = 7;
  swapcontext(&b, &a);
  puts("b2");
  setcontext(&a);
}
struct gen {
  ucontext_t self, caller;
  int value, done;
};
static void produce(uint32_t lo, uint32_t hi) {
  struct gen *g = (struct gen *)((uintptr_t)lo | ((uintptr_t)hi << 32));
  for (int i = 0; i < 4; ++i) {
    g->value = i * i;
    swapcontext(&g->self, &g->caller);
  }
  g->done = 1;
}
static struct gen *make(void) {
  struct gen *g = calloc(1, sizeof *g);
  getcontext(&g->self);
  g->self.uc_stack.ss_sp = malloc(65536);
  g->self.uc_stack.ss_size = 65536;
  g->self.uc_link = &g->caller;
  uintptr_t p = (uintptr_t)g;
  makecontext(&g->self, (void (*)(void))produce, 2, (uint32_t)p,
              (uint32_t)(p >> 32));
  return g;
}
static int next(struct gen *g) {
  swapcontext(&g->caller, &g->self);
  return !g->done;
}
static void last(void) { puts("last"); }
int main(void) {
  static char s1[65536], s2[65536];
  getcontext(&a);
  a.uc_stack.ss_sp = s1;
  a.uc_stack.ss_size = sizeof s1;
  a.uc_link = &main_context;
  sigemptyset(&a.uc_sigmask);
  makecontext(&a, first, 0);
  getcontext(&b);
  b.uc_stack.ss_sp = s2;
  b.uc_stack.ss_size = sizeof s2;
  b.uc_link = 0;
  makecontext(&b, (void (*)(void))second, 2, 3, -4);
  printf("%d %d\n", swapcontext(&main_context, &a), local);
  struct gen *g = make(), *h = make();
  next(h);
  while (next(g)) {
    printf("%d", g->value);
    if (next(h))
      printf(" %d", h->value);
    puts("");
  }
  free(g->self.uc_stack.ss_sp);
  free(g);
  getcontext(&a);
  a.uc_link = 0;
  a.uc_stack.ss_sp = s1;
  a.uc_stack.ss_size = sizeof s1;
  makecontext(&a, last, 0);
  fflush(stdout);
  setcontext(&a);
}
