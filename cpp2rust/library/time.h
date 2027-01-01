// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The timers, whose struct sigevent the runtime doesn't know. Without a
// namespace.
#ifndef CPP2RUST_LIBRARY_TIME_H
#define CPP2RUST_LIBRARY_TIME_H

#define timer_create(clock, event, timer)                                      \
  __system_timer_create(clock, event, timer)
#define timer_delete(timer) __system_timer_delete(timer)
#define timer_settime(timer, flags, value, old)                                \
  __system_timer_settime(timer, flags, value, old)
#define timer_gettime(timer, value) __system_timer_gettime(timer, value)
#define timer_getoverrun(timer) __system_timer_getoverrun(timer)
#define getdate(string) __system_getdate(string)
#define strptime_l __system_strptime_l
#include_next <time.h>
#undef getdate
#undef strptime_l
#undef timer_create
#undef timer_delete
#undef timer_settime
#undef timer_gettime
#undef timer_getoverrun

#ifdef __USE_POSIX199309
#include <bits/types/sigevent_t.h>
#include <bits/types/struct_itimerspec.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// Returns the number of the timer or -1.
long __cpp2rust_timer_create(int clock, int notify, int sig,
                             unsigned long value, int thread);
// Calls the function in a thread whenever the timer expires.
long __cpp2rust_timer_create_thread(int clock, void (*function)(void *),
                                    void *arg);
int __cpp2rust_timer_delete(long id);
// The times are the seconds and nanoseconds of the interval and the value.
int __cpp2rust_timer_settime(long id, int flags, const long *time, long *old);
int __cpp2rust_timer_gettime(long id, long *time);
int __cpp2rust_timer_getoverrun(long id);
extern void *malloc(size_t) __THROW;
#ifdef __USE_GNU
extern locale_t uselocale(locale_t) __THROW;
#endif
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 56 "time.h"
struct __cpp2rust_timer_event {
  void (*function)(__sigval_t);
  __sigval_t value;
};

static inline void __cpp2rust_run_timer(void *arg) {
  struct __cpp2rust_timer_event *event = (struct __cpp2rust_timer_event *)arg;
  event->function(event->value);
}

static inline int timer_create(clockid_t clock, struct sigevent *event,
                               timer_t *timer) {
  long id;
  // SIGEV_THREAD
  if (event && event->sigev_notify == 2) {
    struct __cpp2rust_timer_event *copy =
        (struct __cpp2rust_timer_event *)malloc(
            sizeof(struct __cpp2rust_timer_event));
    copy->function = event->sigev_notify_function;
    copy->value = event->sigev_value;
    id = __cpp2rust_timer_create_thread(clock, __cpp2rust_run_timer, copy);
  } else if (event) {
    int thread = 0;
    // SIGEV_THREAD_ID
    if (event->sigev_notify == 4) {
      thread = event->_sigev_un._tid;
    }
    id = __cpp2rust_timer_create(clock, event->sigev_notify, event->sigev_signo,
                                 (unsigned long)event->sigev_value.sival_ptr,
                                 thread);
  } else {
    id = __cpp2rust_timer_create(clock, -1, 0, 0, 0);
  }
  if (id < 0) {
    return -1;
  }
  *timer = (timer_t)id;
  return 0;
}

static inline int timer_delete(timer_t timer) {
  return __cpp2rust_timer_delete((long)timer);
}

static inline int timer_settime(timer_t timer, int flags,
                                const struct itimerspec *value,
                                struct itimerspec *old) {
  long time[4] = {value->it_interval.tv_sec, value->it_interval.tv_nsec,
                  value->it_value.tv_sec, value->it_value.tv_nsec};
  long old_time[4];
  int result = __cpp2rust_timer_settime((long)timer, flags, time, old_time);
  if (result == 0 && old) {
    old->it_interval.tv_sec = old_time[0];
    old->it_interval.tv_nsec = old_time[1];
    old->it_value.tv_sec = old_time[2];
    old->it_value.tv_nsec = old_time[3];
  }
  return result;
}

static inline int timer_gettime(timer_t timer, struct itimerspec *value) {
  long time[4];
  int result = __cpp2rust_timer_gettime((long)timer, time);
  if (result == 0) {
    value->it_interval.tv_sec = time[0];
    value->it_interval.tv_nsec = time[1];
    value->it_value.tv_sec = time[2];
    value->it_value.tv_nsec = time[3];
  }
  return result;
}

static inline int timer_getoverrun(timer_t timer) {
  return __cpp2rust_timer_getoverrun((long)timer);
}

#ifdef __USE_XOPEN_EXTENDED
static int __cpp2rust_getdate_err;
#define getdate_err __cpp2rust_getdate_err

static inline struct tm *getdate(const char *string) {
  static struct tm result;
  int error = getdate_r(string, &result);
  if (error) {
    __cpp2rust_getdate_err = error;
    return NULL;
  }
  return &result;
}
#endif
#endif

#ifdef __USE_GNU
static inline char *strptime_l(const char *string, const char *format,
                               struct tm *time, locale_t locale) {
  locale_t old = uselocale(locale);
  char *end = strptime(string, format, time);
  uselocale(old);
  return end;
}
#endif
#endif
