// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Does what a struct sigevent tells, without a namespace.
#ifndef CPP2RUST_LIBRARY_BITS_NOTIFY_H
#define CPP2RUST_LIBRARY_BITS_NOTIFY_H

#include <bits/types/sigevent_t.h>
#include <pthread.h>
#include <signal.h>
#include <stdlib.h>
#include <unistd.h>

// Not a system header, even if one includes it.
# 16 "bits/cpp2rust_notify.h"
struct __cpp2rust_notification {
  void (*__function)(union sigval);
  union sigval __value;
};

static inline void *__cpp2rust_run_notification(void *arg) {
  struct __cpp2rust_notification notification =
      *(struct __cpp2rust_notification *)arg;
  free(arg);
  notification.__function(notification.__value);
  return 0;
}

static inline void __cpp2rust_notify(const struct sigevent *event) {
  if (event->sigev_notify == SIGEV_SIGNAL) {
    sigqueue(getpid(), event->sigev_signo, event->sigev_value);
  } else if (event->sigev_notify == SIGEV_THREAD) {
    struct __cpp2rust_notification *notification =
        (struct __cpp2rust_notification *)malloc(
            sizeof(struct __cpp2rust_notification));
    notification->__function = event->sigev_notify_function;
    notification->__value = event->sigev_value;
    pthread_t thread;
    pthread_create(&thread, 0, __cpp2rust_run_notification, notification);
    pthread_detach(thread);
  }
}

#endif
