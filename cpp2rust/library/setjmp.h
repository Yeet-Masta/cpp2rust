// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The converter translates the calls to __cpp2rust_setjmp, see
// converter/jumps.h, and longjmp calls the runtime. These are without a
// namespace.
#ifndef _SETJMP_H
#define _SETJMP_H 1

#include <bits/types/struct___jmp_buf_tag.h>
#include <features.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
int __cpp2rust_setjmp(unsigned long *target);
void __cpp2rust_longjmp(unsigned long frame, unsigned long label, int value)
    __attribute__((__noreturn__));
unsigned long __cpp2rust_sigprocmask(int how, unsigned long set, int *error);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 27 "setjmp.h"
typedef struct __jmp_buf_tag jmp_buf[1];
typedef struct __jmp_buf_tag sigjmp_buf[1];

#ifdef __cplusplus
extern "C" {
#endif
inline unsigned long *__cpp2rust_save_mask(struct __jmp_buf_tag *env,
                                           int save) {
  env->__mask_was_saved = save;
  if (save) {
    int error = 0;
    env->__saved_mask = __cpp2rust_sigprocmask(-1, 0, &error);
  }
  return env->__target;
}

__attribute__((__noreturn__)) inline void longjmp(struct __jmp_buf_tag env[1],
                                                  int value) {
  if (env->__mask_was_saved) {
    int error = 0;
    __cpp2rust_sigprocmask(2, env->__saved_mask, &error);
  }
  __cpp2rust_longjmp(env->__target[0], env->__target[1], value);
}

__attribute__((__noreturn__)) inline void _longjmp(struct __jmp_buf_tag env[1],
                                                   int value) {
  longjmp(env, value);
}

__attribute__((__noreturn__)) inline void
siglongjmp(struct __jmp_buf_tag env[1], int value) {
  longjmp(env, value);
}
#ifdef __cplusplus
}
#endif

#define setjmp(env) __cpp2rust_setjmp(__cpp2rust_save_mask(env, 0))
#define _setjmp(env) setjmp(env)
#define sigsetjmp(env, save) __cpp2rust_setjmp(__cpp2rust_save_mask(env, save))

#endif
