// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [depr.util.smartptr.shared.atomic] and [util.smartptr.atomic]. Only one
// thread of a translated program runs at a time.
#ifndef _SHARED_PTR_ATOMIC_H
#define _SHARED_PTR_ATOMIC_H 1

#include <bits/atomic_base.h>
#include <bits/shared_ptr.h>

// Not a system header, even if one includes it.
# 15 "bits/shared_ptr_atomic.h"
namespace std {
template <class T> bool atomic_is_lock_free(const shared_ptr<T> *) {
  return false;
}
template <class T> shared_ptr<T> atomic_load(const shared_ptr<T> *p) {
  return *p;
}
template <class T>
shared_ptr<T> atomic_load_explicit(const shared_ptr<T> *p, memory_order) {
  return *p;
}
template <class T> void atomic_store(shared_ptr<T> *p, shared_ptr<T> value) {
  p->swap(value);
}
template <class T>
void atomic_store_explicit(shared_ptr<T> *p, shared_ptr<T> value,
                           memory_order) {
  p->swap(value);
}
template <class T>
shared_ptr<T> atomic_exchange(shared_ptr<T> *p, shared_ptr<T> value) {
  p->swap(value);
  return value;
}
template <class T>
shared_ptr<T> atomic_exchange_explicit(shared_ptr<T> *p, shared_ptr<T> value,
                                       memory_order) {
  p->swap(value);
  return value;
}
template <class T>
bool atomic_compare_exchange_strong(shared_ptr<T> *p, shared_ptr<T> *expected,
                                    shared_ptr<T> value) {
  if (*p == *expected && !p->owner_before(*expected) &&
      !expected->owner_before(*p)) {
    *p = std::move(value);
    return true;
  }
  *expected = *p;
  return false;
}
template <class T>
bool atomic_compare_exchange_weak(shared_ptr<T> *p, shared_ptr<T> *expected,
                                  shared_ptr<T> value) {
  return std::atomic_compare_exchange_strong(p, expected, std::move(value));
}
template <class T>
bool atomic_compare_exchange_strong_explicit(shared_ptr<T> *p,
                                             shared_ptr<T> *expected,
                                             shared_ptr<T> value, memory_order,
                                             memory_order) {
  return std::atomic_compare_exchange_strong(p, expected, std::move(value));
}
template <class T>
bool atomic_compare_exchange_weak_explicit(shared_ptr<T> *p,
                                           shared_ptr<T> *expected,
                                           shared_ptr<T> value, memory_order,
                                           memory_order) {
  return std::atomic_compare_exchange_strong(p, expected, std::move(value));
}

#if __cplusplus >= 202002L
#define __cpp_lib_atomic_shared_ptr 201711L

// A shared_ptr or a weak_ptr that is replaced at once.
template <class P> class __cpp2rust_atomic_smart_pointer {
public:
  typedef P value_type;
  static constexpr bool is_always_lock_free = false;

  constexpr __cpp2rust_atomic_smart_pointer() noexcept = default;
  __cpp2rust_atomic_smart_pointer(P value) noexcept
      : value_(std::move(value)) {}
  __cpp2rust_atomic_smart_pointer(const __cpp2rust_atomic_smart_pointer &) =
      delete;
  void operator=(const __cpp2rust_atomic_smart_pointer &) = delete;

  bool is_lock_free() const noexcept { return false; }
  void store(P value, memory_order = memory_order_seq_cst) noexcept {
    value_ = std::move(value);
  }
  P load(memory_order = memory_order_seq_cst) const noexcept { return value_; }
  operator P() const noexcept { return value_; }
  P exchange(P value, memory_order = memory_order_seq_cst) noexcept {
    value_.swap(value);
    return value;
  }
  bool compare_exchange_strong(P &expected, P value, memory_order,
                               memory_order) noexcept {
    return compare_exchange_strong(expected, std::move(value));
  }
  bool compare_exchange_strong(P &expected, P value,
                               memory_order = memory_order_seq_cst) noexcept {
    if (__holds(expected)) {
      value_ = std::move(value);
      return true;
    }
    expected = value_;
    return false;
  }
  bool compare_exchange_weak(P &expected, P value, memory_order,
                             memory_order) noexcept {
    return compare_exchange_strong(expected, std::move(value));
  }
  bool compare_exchange_weak(P &expected, P value,
                             memory_order = memory_order_seq_cst) noexcept {
    return compare_exchange_strong(expected, std::move(value));
  }
  void wait(P old, memory_order = memory_order_seq_cst) const noexcept {
    while (__holds(old)) {
      sched_yield();
    }
  }
  void notify_one() noexcept {}
  void notify_all() noexcept {}

private:
  // Whether both own the same object and store the same pointer.
  bool __holds(const P &other) const noexcept {
    return !value_.owner_before(other) && !other.owner_before(value_) &&
           __pointer(value_) == __pointer(other);
  }
  template <class T>
  static const volatile void *__pointer(const shared_ptr<T> &p) noexcept {
    return p.get();
  }
  template <class T>
  static const volatile void *__pointer(const weak_ptr<T> &p) noexcept {
    return p.lock().get();
  }

  P value_;
};

template <class T>
struct atomic<shared_ptr<T>> : __cpp2rust_atomic_smart_pointer<shared_ptr<T>> {
  constexpr atomic() noexcept = default;
  constexpr atomic(nullptr_t) noexcept : atomic() {}
  atomic(shared_ptr<T> value) noexcept
      : __cpp2rust_atomic_smart_pointer<shared_ptr<T>>(std::move(value)) {}
  atomic(const atomic &) = delete;
  void operator=(const atomic &) = delete;
  void operator=(shared_ptr<T> value) noexcept {
    this->store(std::move(value));
  }
  void operator=(nullptr_t) noexcept { this->store(nullptr); }
};
template <class T>
struct atomic<weak_ptr<T>> : __cpp2rust_atomic_smart_pointer<weak_ptr<T>> {
  constexpr atomic() noexcept = default;
  atomic(weak_ptr<T> value) noexcept
      : __cpp2rust_atomic_smart_pointer<weak_ptr<T>>(std::move(value)) {}
  atomic(const atomic &) = delete;
  void operator=(const atomic &) = delete;
  void operator=(weak_ptr<T> value) noexcept { this->store(std::move(value)); }
};
#endif
} // namespace std
#endif
