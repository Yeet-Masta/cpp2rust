// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take a struct sigaction or a sigset_t, whose translations
// the runtime doesn't know, in terms of those of the runtime, which have rules.
// These are without a namespace.
#ifndef CPP2RUST_LIBRARY_SIGNAL_H
#define CPP2RUST_LIBRARY_SIGNAL_H

#define sigaction(sig, act, old) __system_sigaction(sig, act, old)
#define sigemptyset(set) __system_sigemptyset(set)
#define sigfillset(set) __system_sigfillset(set)
#define sigaddset(set, sig) __system_sigaddset(set, sig)
#define sigdelset(set, sig) __system_sigdelset(set, sig)
#define sigismember(set, sig) __system_sigismember(set, sig)
#define sigprocmask(how, set, old) __system_sigprocmask(how, set, old)
#define pthread_sigmask(how, set, old) __system_pthread_sigmask(how, set, old)
#define sigpending(set) __system_sigpending(set)
#define sigsuspend(set) __system_sigsuspend(set)
#define sigwait(set, sig) __system_sigwait(set, sig)
#define sigwaitinfo(set, info) __system_sigwaitinfo(set, info)
#define sigtimedwait(set, info, time) __system_sigtimedwait(set, info, time)
#define sigqueue(pid, sig, value) __system_sigqueue(pid, sig, value)
#define sigaltstack(stack, old) __system_sigaltstack(stack, old)
#define sigisemptyset(set) __system_sigisemptyset(set)
#define sigandset(set, left, right) __system_sigandset(set, left, right)
#define sigorset(set, left, right) __system_sigorset(set, left, right)
#define sigset(sig, handler) __system_sigset(sig, handler)
#define psiginfo(info, text) __system_psiginfo(info, text)
#define sysv_signal(sig, handler) __system_sysv_signal(sig, handler)
#define pthread_sigqueue __system_pthread_sigqueue
#include_next <signal.h>
#undef sigaction
#undef sigemptyset
#undef sigfillset
#undef sigaddset
#undef sigdelset
#undef sigismember
#undef sigprocmask
#undef pthread_sigmask
#undef sigpending
#undef sigsuspend
#undef sigwait
#undef sigwaitinfo
#undef sigtimedwait
#undef sigqueue
#undef sigaltstack
#undef sigisemptyset
#undef sigandset
#undef sigorset
#undef sigset
#undef psiginfo
#undef sysv_signal
#undef pthread_sigqueue

#ifdef __USE_POSIX
#include <errno.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// Installs the handler if how is 1. Gives the previous one, and changes flags
// and mask to those of it. A handler with SA_SIGINFO isn't given.
__sighandler_t __cpp2rust_sigaction(int sig, int how, __sighandler_t handler,
                                    int *flags, unsigned long *mask,
                                    int *error);
// The function that is called for a signal with SA_SIGINFO.
void __cpp2rust_set_siginfo_handler(void (*handler)(int, int, int, int,
                                                    unsigned, int, long, int,
                                                    unsigned long));
// The mask of the thread before the call. It doesn't change it if how is -1.
unsigned long __cpp2rust_sigprocmask(int how, unsigned long set, int *error);
unsigned long __cpp2rust_sigpending(void);
int __cpp2rust_sigsuspend(unsigned long set);
int __cpp2rust_sigwait(unsigned long set, int *sig);
// Sets the arguments of a handler of signals with SA_SIGINFO, without the
// signal, which is the result. Waits for ever if sec is negative.
int __cpp2rust_sigtimedwait(unsigned long set, long sec, long nsec,
                            long *fields);
int __cpp2rust_sigqueue(int pid, int sig, unsigned long value);
#ifdef __linux__
int __cpp2rust_pthread_sigqueue(unsigned long thread, int sig,
                                unsigned long value);
#endif
// The value is the address, the band or the process of the signal.
void __cpp2rust_psiginfo(const char *text, int sig, int code, long value,
                         unsigned uid, int status);
// Changes the stack if has_new isn't 0.
int __cpp2rust_sigaltstack(int has_new, void *stack, int flags,
                           unsigned long size, void **old, int *old_flags,
                           unsigned long *old_size);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 99 "signal.h"
#if defined __USE_POSIX199309 || defined __USE_XOPEN_EXTENDED
// The handlers of signals with SA_SIGINFO.
static void (*__cpp2rust_actions[65])(int, siginfo_t *, void *);

static inline void __cpp2rust_set_info(siginfo_t *info, int sig, int code,
                                       int error, int pid, unsigned uid,
                                       int status, long band, int fd,
                                       unsigned long value) {
  *info = (siginfo_t){};
  info->si_signo = sig;
  info->si_code = code;
  info->si_errno = error;
  if (code > 0 && sig == SIGPOLL) {
    info->si_band = band;
    info->si_fd = fd;
  } else if (code > 0 && (sig == SIGILL || sig == SIGFPE || sig == SIGSEGV ||
                          sig == SIGBUS || sig == SIGTRAP)) {
    info->si_addr = (void *)value;
  } else {
    info->si_pid = pid;
    info->si_uid = uid;
    if (code < 0) {
      if (value >> 32) {
        info->si_value.sival_ptr = (void *)value;
      } else {
        info->si_value.sival_int = (int)value;
      }
    } else {
      info->si_status = status;
    }
  }
}

static void __cpp2rust_handle_info(int sig, int code, int error, int pid,
                                   unsigned uid, int status, long band, int fd,
                                   unsigned long value) {
  siginfo_t info;
  __cpp2rust_set_info(&info, sig, code, error, pid, uid, status, band, fd,
                      value);
  __cpp2rust_actions[sig](sig, &info, 0);
}
#endif

#ifdef __cplusplus
extern "C" {
#endif
inline int sigemptyset(sigset_t *set) {
  for (unsigned i = 0; i < sizeof(set->__val) / sizeof(set->__val[0]); ++i) {
    set->__val[i] = 0;
  }
  return 0;
}

// Without the two signals that glibc uses.
inline int sigfillset(sigset_t *set) {
  for (unsigned i = 0; i < sizeof(set->__val) / sizeof(set->__val[0]); ++i) {
    set->__val[i] = ~0ul;
  }
  set->__val[0] = ~(3ul << 31);
  return 0;
}

inline int sigaddset(sigset_t *set, int sig) {
  if (sig < 1 || sig > 64 || sig == 32 || sig == 33) {
    errno = EINVAL;
    return -1;
  }
  set->__val[0] |= 1ul << (sig - 1);
  return 0;
}

inline int sigdelset(sigset_t *set, int sig) {
  if (sig < 1 || sig > 64 || sig == 32 || sig == 33) {
    errno = EINVAL;
    return -1;
  }
  set->__val[0] &= ~(1ul << (sig - 1));
  return 0;
}

inline int sigismember(const sigset_t *set, int sig) {
  if (sig < 1 || sig > 64) {
    errno = EINVAL;
    return -1;
  }
  return (set->__val[0] >> (sig - 1)) & 1;
}

#ifdef __USE_GNU
inline int sigisemptyset(const sigset_t *set) {
  for (unsigned i = 0; i < sizeof(set->__val) / sizeof(set->__val[0]); ++i) {
    if (set->__val[i]) {
      return 0;
    }
  }
  return 1;
}

inline int sigandset(sigset_t *set, const sigset_t *left,
                     const sigset_t *right) {
  for (unsigned i = 0; i < sizeof(set->__val) / sizeof(set->__val[0]); ++i) {
    set->__val[i] = left->__val[i] & right->__val[i];
  }
  return 0;
}

inline int sigorset(sigset_t *set, const sigset_t *left,
                    const sigset_t *right) {
  for (unsigned i = 0; i < sizeof(set->__val) / sizeof(set->__val[0]); ++i) {
    set->__val[i] = left->__val[i] | right->__val[i];
  }
  return 0;
}
#endif

inline int pthread_sigmask(int how, const sigset_t *set, sigset_t *old) {
  int error = 0;
  unsigned long mask =
      __cpp2rust_sigprocmask(set ? how : -1, set ? set->__val[0] : 0, &error);
  if (!error && old) {
    sigemptyset(old);
    old->__val[0] = mask;
  }
  return error;
}

inline int sigprocmask(int how, const sigset_t *set, sigset_t *old) {
  int error = pthread_sigmask(how, set, old);
  if (error) {
    errno = error;
    return -1;
  }
  return 0;
}

inline int sigpending(sigset_t *set) {
  sigemptyset(set);
  set->__val[0] = __cpp2rust_sigpending();
  return 0;
}

inline int sigsuspend(const sigset_t *set) {
  return __cpp2rust_sigsuspend(set->__val[0]);
}

inline int sigwait(const sigset_t *set, int *sig) {
  return __cpp2rust_sigwait(set->__val[0], sig);
}

#ifdef __USE_POSIX199309
static inline int sigtimedwait(const sigset_t *set, siginfo_t *info,
                               const struct timespec *time) {
  if (time &&
      (time->tv_sec < 0 || time->tv_nsec < 0 || time->tv_nsec >= 1000000000)) {
    errno = EINVAL;
    return -1;
  }
  long f[8];
  int sig = __cpp2rust_sigtimedwait(set->__val[0], time ? time->tv_sec : -1,
                                    time ? time->tv_nsec : 0, f);
  if (sig > 0 && info) {
    __cpp2rust_set_info(info, sig, (int)f[0], (int)f[1], (int)f[2],
                        (unsigned)f[3], (int)f[4], f[5], (int)f[6],
                        (unsigned long)f[7]);
  }
  return sig;
}

static inline int sigwaitinfo(const sigset_t *set, siginfo_t *info) {
  return sigtimedwait(set, info, 0);
}

static inline int sigqueue(__pid_t pid, int sig, const union sigval value) {
  return __cpp2rust_sigqueue(pid, sig, (unsigned long)value.sival_ptr);
}

#if defined __USE_GNU && defined __linux__
static inline int pthread_sigqueue(pthread_t thread, int sig,
                                   const union sigval value) {
  return __cpp2rust_pthread_sigqueue(thread, sig,
                                     (unsigned long)value.sival_ptr);
}
#endif
#endif

static inline int sigaction(int sig, const struct sigaction *act,
                            struct sigaction *old) {
  int flags = act ? act->sa_flags : 0;
  unsigned long mask = act ? act->sa_mask.__val[0] : 0;
  int error = 0;
  __sighandler_t handler = 0;
#if defined __USE_POSIX199309 || defined __USE_XOPEN_EXTENDED
  void (*previous)(int, siginfo_t *, void *) = 0;
  if (sig > 0 && sig < 65) {
    previous = __cpp2rust_actions[sig];
  }
  if (act && (act->sa_flags & SA_SIGINFO)) {
    if (sig > 0 && sig < 65) {
      __cpp2rust_actions[sig] = act->sa_sigaction;
    }
    __cpp2rust_set_siginfo_handler(__cpp2rust_handle_info);
  } else
#endif
      if (act) {
    handler = act->sa_handler;
  }
  handler = __cpp2rust_sigaction(sig, act != 0, handler, &flags, &mask, &error);
  if (error) {
    errno = error;
    return -1;
  }
  if (old) {
    old->sa_flags = flags;
    sigemptyset(&old->sa_mask);
    old->sa_mask.__val[0] = mask;
#if defined __USE_POSIX199309 || defined __USE_XOPEN_EXTENDED
    if (flags & SA_SIGINFO) {
      old->sa_sigaction = previous;
      return 0;
    }
#endif
    old->sa_handler = handler;
  }
  return 0;
}

#if defined __USE_XOPEN_EXTENDED || defined __USE_XOPEN2K8
static inline int sigaltstack(const stack_t *stack, stack_t *old) {
  void *old_stack;
  int old_flags;
  unsigned long old_size;
  int result = __cpp2rust_sigaltstack(
      stack != 0, stack ? stack->ss_sp : 0, stack ? stack->ss_flags : 0,
      stack ? stack->ss_size : 0, &old_stack, &old_flags, &old_size);
  if (result == 0 && old) {
    old->ss_sp = old_stack;
    old->ss_flags = old_flags;
    old->ss_size = old_size;
  }
  return result;
}
#endif

#ifdef __USE_XOPEN_EXTENDED
#ifdef __USE_GNU
static inline __sighandler_t sysv_signal(int sig, __sighandler_t handler) {
  struct sigaction action;
  struct sigaction old;
  action.sa_handler = handler;
  action.sa_flags = (int)(SA_RESETHAND | SA_NODEFER);
  sigemptyset(&action.sa_mask);
  return sigaction(sig, &action, &old) < 0 ? SIG_ERR : old.sa_handler;
}
#endif

static inline __sighandler_t sigset(int sig, __sighandler_t handler) {
  sigset_t set;
  sigset_t old_set;
  sigemptyset(&set);
  if (sigaddset(&set, sig) < 0) {
    return SIG_ERR;
  }
  struct sigaction action;
  // SIG_HOLD
  if (handler == (__sighandler_t)2) {
    if (sigprocmask(SIG_BLOCK, &set, &old_set) < 0 ||
        sigaction(sig, 0, &action) < 0) {
      return SIG_ERR;
    }
  } else {
    struct sigaction new_action;
    new_action.sa_handler = handler;
    new_action.sa_flags = 0;
    sigemptyset(&new_action.sa_mask);
    if (sigaction(sig, &new_action, &action) < 0 ||
        sigprocmask(SIG_UNBLOCK, &set, &old_set) < 0) {
      return SIG_ERR;
    }
  }
  return sigismember(&old_set, sig) ? (__sighandler_t)2 : action.sa_handler;
}
#endif

#ifdef __USE_XOPEN2K8
static inline void psiginfo(const siginfo_t *info, const char *text) {
  int sig = info->si_signo;
  long value = info->si_pid;
  if (sig == SIGPOLL) {
    value = info->si_band;
  } else if (sig == SIGILL || sig == SIGFPE || sig == SIGSEGV ||
             sig == SIGBUS) {
    value = (long)info->si_addr;
  }
  __cpp2rust_psiginfo(text, sig, info->si_code, value, info->si_uid,
                      sig == SIGCHLD ? info->si_status : 0);
}
#endif
#ifdef __cplusplus
}
#endif
#endif
#endif
