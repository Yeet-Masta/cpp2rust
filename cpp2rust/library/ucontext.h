// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions on user contexts, in terms of those of the runtime. Without a
// namespace.
#ifndef CPP2RUST_LIBRARY_UCONTEXT_H
#define CPP2RUST_LIBRARY_UCONTEXT_H

#define getcontext(context) __system_getcontext(context)
#define setcontext(context) __system_setcontext(context)
#define swapcontext(old, context) __system_swapcontext(old, context)
#define makecontext __system_makecontext
#include_next <ucontext.h>
#undef getcontext
#undef setcontext
#undef swapcontext
#undef makecontext

#include <stdarg.h>
#include <stdlib.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
unsigned long __cpp2rust_save_context(void *context);
// Calls entry(arg), which returns the place to go on at.
unsigned long __cpp2rust_make_context(void *context,
                                      unsigned long (*entry)(void *),
                                      void *arg);
// Sets from to the place that it leaves, unless it is null, as old then is.
int __cpp2rust_switch_context(void *old, const void *context,
                              unsigned long *from, unsigned long to);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 40 "ucontext.h"
struct __cpp2rust_context_start {
  void (*__function)(void);
  int __count;
  int __args[8];
  // Its place is known once the program switches from it.
  ucontext_t *__link;
};

static inline unsigned long __cpp2rust_run_context(void *arg) {
  struct __cpp2rust_context_start start =
      *(struct __cpp2rust_context_start *)arg;
  free(arg);
  int *a = start.__args;
  switch (start.__count) {
  case 0:
    start.__function();
    break;
  case 1:
    ((void (*)(int))start.__function)(a[0]);
    break;
  case 2:
    ((void (*)(int, int))start.__function)(a[0], a[1]);
    break;
  case 3:
    ((void (*)(int, int, int))start.__function)(a[0], a[1], a[2]);
    break;
  case 4:
    ((void (*)(int, int, int, int))start.__function)(a[0], a[1], a[2], a[3]);
    break;
  case 5:
    ((void (*)(int, int, int, int, int))start.__function)(a[0], a[1], a[2],
                                                          a[3], a[4]);
    break;
  case 6:
    ((void (*)(int, int, int, int, int, int))start.__function)(
        a[0], a[1], a[2], a[3], a[4], a[5]);
    break;
  case 7:
    ((void (*)(int, int, int, int, int, int, int))start.__function)(
        a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
    break;
  default:
    ((void (*)(int, int, int, int, int, int, int, int))start.__function)(
        a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
  }
  if (!start.__link) {
    exit(0);
  }
  return start.__link->__place;
}

#ifdef __cplusplus
extern "C" {
#endif
static inline int getcontext(ucontext_t *context) {
  context->__place = __cpp2rust_save_context(context);
  return 0;
}

static inline int setcontext(const ucontext_t *context) {
  return __cpp2rust_switch_context(NULL, context, NULL, context->__place);
}

static inline int swapcontext(ucontext_t *old, const ucontext_t *context) {
  return __cpp2rust_switch_context(old, context, &old->__place,
                                   context->__place);
}

// The arguments are integers of the size of int.
static inline void makecontext(ucontext_t *context, void (*function)(void),
                               int count, ...) {
  struct __cpp2rust_context_start *start =
      (struct __cpp2rust_context_start *)malloc(
          sizeof(struct __cpp2rust_context_start));
  start->__function = function;
  start->__count = count;
  start->__link = context->uc_link;
  va_list args;
  va_start(args, count);
  for (int i = 0; i < count && i < 8; ++i) {
    start->__args[i] = va_arg(args, int);
  }
  va_end(args);
  context->__place =
      __cpp2rust_make_context(context, __cpp2rust_run_context, start);
}
#ifdef __cplusplus
}
#endif
#endif
