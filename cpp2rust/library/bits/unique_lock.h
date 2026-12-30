// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [thread.lock.unique]
#ifndef _GLIBCXX_UNIQUE_LOCK_H
#define _GLIBCXX_UNIQUE_LOCK_H 1

#include <bits/chrono.h>
#include <bits/move.h>
#include <bits/std_mutex.h>

// Not a system header, even if one includes it.
# 15 "bits/unique_lock.h"
namespace std {
template <class Mutex> class unique_lock {
public:
  typedef Mutex mutex_type;

  unique_lock() noexcept : mutex_(nullptr), owns_(false) {}
  explicit unique_lock(Mutex &mutex) : mutex_(&mutex), owns_(false) { lock(); }
  unique_lock(Mutex &mutex, defer_lock_t) noexcept
      : mutex_(&mutex), owns_(false) {}
  unique_lock(Mutex &mutex, try_to_lock_t)
      : mutex_(&mutex), owns_(mutex.try_lock()) {}
  unique_lock(Mutex &mutex, adopt_lock_t) noexcept
      : mutex_(&mutex), owns_(true) {}
  template <class Clock, class Duration>
  unique_lock(Mutex &mutex, const chrono::time_point<Clock, Duration> &time)
      : mutex_(&mutex), owns_(mutex.try_lock_until(time)) {}
  template <class Rep, class Period>
  unique_lock(Mutex &mutex, const chrono::duration<Rep, Period> &time)
      : mutex_(&mutex), owns_(mutex.try_lock_for(time)) {}
  unique_lock(unique_lock &&other) noexcept
      : mutex_(other.mutex_), owns_(other.owns_) {
    other.mutex_ = nullptr;
    other.owns_ = false;
  }
  ~unique_lock() {
    if (owns_) {
      mutex_->unlock();
    }
  }
  unique_lock &operator=(unique_lock &&other) noexcept {
    unique_lock(std::move(other)).swap(*this);
    return *this;
  }

  void lock() {
    check();
    mutex_->lock();
    owns_ = true;
  }
  bool try_lock() {
    check();
    owns_ = mutex_->try_lock();
    return owns_;
  }
  template <class Rep, class Period>
  bool try_lock_for(const chrono::duration<Rep, Period> &time) {
    check();
    owns_ = mutex_->try_lock_for(time);
    return owns_;
  }
  template <class Clock, class Duration>
  bool try_lock_until(const chrono::time_point<Clock, Duration> &time) {
    check();
    owns_ = mutex_->try_lock_until(time);
    return owns_;
  }
  void unlock() {
    if (!owns_) {
      __cpp2rust_check_thread(EPERM);
    }
    mutex_->unlock();
    owns_ = false;
  }

  void swap(unique_lock &other) noexcept {
    std::swap(mutex_, other.mutex_);
    std::swap(owns_, other.owns_);
  }
  Mutex *release() noexcept {
    Mutex *mutex = mutex_;
    mutex_ = nullptr;
    owns_ = false;
    return mutex;
  }
  bool owns_lock() const noexcept { return owns_; }
  explicit operator bool() const noexcept { return owns_; }
  Mutex *mutex() const noexcept { return mutex_; }

private:
  void check() const {
    if (mutex_ == nullptr) {
      __cpp2rust_check_thread(EPERM);
    }
    if (owns_) {
      __cpp2rust_check_thread(EDEADLK);
    }
  }

  Mutex *mutex_;
  bool owns_;
};
template <class Mutex>
void swap(unique_lock<Mutex> &a, unique_lock<Mutex> &b) noexcept {
  a.swap(b);
}
} // namespace std
#endif
