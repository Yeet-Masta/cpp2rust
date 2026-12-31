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
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 72 "signal.h"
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
#ifdef __cplusplus
}
#endif
#endif
#endif
