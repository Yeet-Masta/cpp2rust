// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// What the classes of the library that several threads may share use.
#ifndef CPP2RUST_LOCK_H
#define CPP2RUST_LOCK_H

#include <bits/c++config.h>
#include <sched.h>

// Not a system header, even if one includes it.
# 14 "bits/cpp2rust_lock.h"
namespace std {
// Holds a lock, which is only ever held for a few operations.
class __cpp2rust_lock {
public:
  explicit __cpp2rust_lock(bool &locked) noexcept : locked_(locked) {
    while (__atomic_exchange_n(&locked_, true, __ATOMIC_ACQUIRE)) {
      sched_yield();
    }
  }
  ~__cpp2rust_lock() { __atomic_store_n(&locked_, false, __ATOMIC_RELEASE); }
  __cpp2rust_lock(const __cpp2rust_lock &) = delete;
  __cpp2rust_lock &operator=(const __cpp2rust_lock &) = delete;

private:
  bool &locked_;
};
} // namespace std
#endif
