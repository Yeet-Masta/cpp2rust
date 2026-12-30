// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [thread.mutex]
#ifndef _GLIBCXX_MUTEX_H
#define _GLIBCXX_MUTEX_H 1

#include <bits/c++config.h>
#include <bits/chrono.h>
#include <pthread.h>
#include <system_error>
#include <time.h>

// Not a system header, even if one includes it.
# 17 "bits/std_mutex.h"
namespace std {
inline void __cpp2rust_check_thread(int error) {
  if (error != 0) {
    throw system_error(error, generic_category());
  }
}

// The time of the system clock when that of another is time.
template <class Clock, class Duration>
struct timespec
__cpp2rust_system_time(const chrono::time_point<Clock, Duration> &time) {
  const chrono::nanoseconds left =
      chrono::duration_cast<chrono::nanoseconds>(time - Clock::now());
  chrono::nanoseconds ns = chrono::duration_cast<chrono::nanoseconds>(
      chrono::system_clock::now().time_since_epoch());
  if (left > left.zero()) {
    ns += left;
  }
  struct timespec result;
  result.tv_sec = ns.count() / 1000000000;
  result.tv_nsec = ns.count() % 1000000000;
  return result;
}

template <class Rep, class Period>
chrono::steady_clock::time_point
__cpp2rust_deadline(const chrono::duration<Rep, Period> &time) {
  return chrono::steady_clock::now() +
         chrono::__detail::ceil<chrono::steady_clock::duration>(time);
}

struct defer_lock_t {
  explicit defer_lock_t() = default;
};
struct try_to_lock_t {
  explicit try_to_lock_t() = default;
};
struct adopt_lock_t {
  explicit adopt_lock_t() = default;
};
#if __cplusplus >= 201703L
inline constexpr defer_lock_t defer_lock{};
inline constexpr try_to_lock_t try_to_lock{};
inline constexpr adopt_lock_t adopt_lock{};
#else
constexpr defer_lock_t defer_lock{};
constexpr try_to_lock_t try_to_lock{};
constexpr adopt_lock_t adopt_lock{};
#endif

class mutex {
public:
  typedef pthread_mutex_t *native_handle_type;

  constexpr mutex() noexcept {}
  ~mutex() { pthread_mutex_destroy(&mutex_); }
  mutex(const mutex &) = delete;
  mutex &operator=(const mutex &) = delete;

  void lock() { __cpp2rust_check_thread(pthread_mutex_lock(&mutex_)); }
  bool try_lock() noexcept { return pthread_mutex_trylock(&mutex_) == 0; }
  void unlock() { pthread_mutex_unlock(&mutex_); }
  native_handle_type native_handle() noexcept { return &mutex_; }

private:
  pthread_mutex_t mutex_ = PTHREAD_MUTEX_INITIALIZER;
};

template <class Mutex> class lock_guard {
public:
  typedef Mutex mutex_type;

  explicit lock_guard(Mutex &mutex) : mutex_(mutex) { mutex_.lock(); }
  lock_guard(Mutex &mutex, adopt_lock_t) noexcept : mutex_(mutex) {}
  ~lock_guard() { mutex_.unlock(); }
  lock_guard(const lock_guard &) = delete;
  lock_guard &operator=(const lock_guard &) = delete;

private:
  Mutex &mutex_;
};
} // namespace std
#endif
