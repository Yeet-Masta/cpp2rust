// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [thread.thread.this]
#ifndef _GLIBCXX_THIS_THREAD_SLEEP_H
#define _GLIBCXX_THIS_THREAD_SLEEP_H 1

#if __cplusplus >= 201103L
#include <bits/chrono.h>
#include <time.h>

// Not a system header, even if one includes it.
# 15 "bits/this_thread_sleep.h"
namespace std {
namespace this_thread {
template <class Rep, class Period>
void sleep_for(const chrono::duration<Rep, Period> &time) {
  if (time <= time.zero()) {
    return;
  }
  const chrono::nanoseconds ns =
      chrono::duration_cast<chrono::nanoseconds>(time);
  struct timespec left;
  left.tv_sec = ns.count() / 1000000000;
  left.tv_nsec = ns.count() % 1000000000;
  while (nanosleep(&left, &left) != 0) {
  }
}
template <class Clock, class Duration>
void sleep_until(const chrono::time_point<Clock, Duration> &time) {
  typename Clock::time_point now = Clock::now();
  while (now < time) {
    this_thread::sleep_for(time - now);
    now = Clock::now();
  }
}
} // namespace this_thread
} // namespace std
#endif
#endif
