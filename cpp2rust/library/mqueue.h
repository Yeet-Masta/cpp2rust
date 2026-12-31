// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// mq_notify, whose struct sigevent the runtime doesn't know. Without a
// namespace.
#ifndef CPP2RUST_LIBRARY_MQUEUE_H
#define CPP2RUST_LIBRARY_MQUEUE_H

#define mq_notify(queue, event) __system_mq_notify(queue, event)
#include_next <mqueue.h>
#undef mq_notify

#include <bits/cpp2rust_notify.h>
#include <poll.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
int __cpp2rust_mq_notify(mqd_t queue, int notify, int sig, unsigned long value);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 27 "mqueue.h"
struct __cpp2rust_queue_event {
  struct sigevent __event;
  mqd_t __queue;
  int __is_cancelled;
};

static struct __cpp2rust_queue_event *__cpp2rust_queue_event;

static inline void *__cpp2rust_wait_for_message(void *arg) {
  struct __cpp2rust_queue_event *event = (struct __cpp2rust_queue_event *)arg;
  struct pollfd queue = {event->__queue, POLLIN, 0};
  while (!event->__is_cancelled && poll(&queue, 1, 10) == 0) {
  }
  if (!event->__is_cancelled) {
    __cpp2rust_queue_event = 0;
    event->__event.sigev_notify_function(event->__event.sigev_value);
  }
  free(event);
  return 0;
}

static inline int mq_notify(mqd_t queue, const struct sigevent *event) {
  if (__cpp2rust_queue_event && !event) {
    __cpp2rust_queue_event->__is_cancelled = 1;
    __cpp2rust_queue_event = 0;
    return 0;
  }
  if (!event) {
    return __cpp2rust_mq_notify(queue, -1, 0, 0);
  }
  if (event->sigev_notify != SIGEV_THREAD) {
    return __cpp2rust_mq_notify(queue, event->sigev_notify, event->sigev_signo,
                                (unsigned long)event->sigev_value.sival_ptr);
  }
  struct __cpp2rust_queue_event *copy =
      (struct __cpp2rust_queue_event *)calloc(1, sizeof *copy);
  copy->__event = *event;
  copy->__queue = queue;
  __cpp2rust_queue_event = copy;
  pthread_t thread;
  pthread_create(&thread, 0, __cpp2rust_wait_for_message, copy);
  pthread_detach(thread);
  return 0;
}

#endif
