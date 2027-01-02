// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [depr.util.smartptr.shared.atomic] and [util.smartptr.atomic]. The
// pointer that an operation replaces is destroyed after it, as the object may
// be, too.
#ifndef _SHARED_PTR_ATOMIC_H
#define _SHARED_PTR_ATOMIC_H 1

#include <bits/atomic_base.h>
#include <bits/cpp2rust_lock.h>
#include <bits/shared_ptr.h>

// Not a system header, even if one includes it.
# 17 "bits/shared_ptr_atomic.h"
namespace std {
// Guards the pointers that the functions are for.
inline bool &__cpp2rust_shared_ptr_lock() noexcept {
  static bool locked = false;
  return locked;
}

template <class T> bool atomic_is_lock_free(const shared_ptr<T> *) {
  return false;
}
template <class T> shared_ptr<T> atomic_load(const shared_ptr<T> *p) {
  __cpp2rust_lock lock(std::__cpp2rust_shared_ptr_lock());
  return *p;
}
template <class T>
shared_ptr<T> atomic_load_explicit(const shared_ptr<T> *p, memory_order) {
  return std::atomic_load(p);
}
template <class T> void atomic_store(shared_ptr<T> *p, shared_ptr<T> value) {
  __cpp2rust_lock lock(std::__cpp2rust_shared_ptr_lock());
  p->swap(value);
}
template <class T>
void atomic_store_explicit(shared_ptr<T> *p, shared_ptr<T> value,
                           memory_order) {
  std::atomic_store(p, std::move(value));
}
template <class T>
shared_ptr<T> atomic_exchange(shared_ptr<T> *p, shared_ptr<T> value) {
  {
    __cpp2rust_lock lock(std::__cpp2rust_shared_ptr_lock());
    p->swap(value);
  }
  return value;
}
template <class T>
shared_ptr<T> atomic_exchange_explicit(shared_ptr<T> *p, shared_ptr<T> value,
                                       memory_order) {
  return std::atomic_exchange(p, std::move(value));
}
template <class T>
bool atomic_compare_exchange_strong(shared_ptr<T> *p, shared_ptr<T> *expected,
                                    shared_ptr<T> value) {
  shared_ptr<T> found;
  {
    __cpp2rust_lock lock(std::__cpp2rust_shared_ptr_lock());
    if (*p == *expected && !p->owner_before(*expected) &&
        !expected->owner_before(*p)) {
      p->swap(value);
      return true;
    }
    found = *p;
  }
  *expected = std::move(found);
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
    __cpp2rust_lock lock(locked_);
    value_.swap(value);
  }
  P load(memory_order = memory_order_seq_cst) const noexcept {
    __cpp2rust_lock lock(locked_);
    return value_;
  }
  operator P() const noexcept { return load(); }
  P exchange(P value, memory_order = memory_order_seq_cst) noexcept {
    {
      __cpp2rust_lock lock(locked_);
      value_.swap(value);
    }
    return value;
  }
  bool compare_exchange_strong(P &expected, P value, memory_order,
                               memory_order) noexcept {
    return compare_exchange_strong(expected, std::move(value));
  }
  bool compare_exchange_strong(P &expected, P value,
                               memory_order = memory_order_seq_cst) noexcept {
    // Released before the function returns, unlike value.
    P found;
    {
      __cpp2rust_lock lock(locked_);
      if (__holds(value_, expected)) {
        found.swap(value_);
        value_.swap(value);
        return true;
      }
      found = value_;
    }
    expected = std::move(found);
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
    while (__holds(load(), old)) {
      sched_yield();
    }
  }
  void notify_one() noexcept {}
  void notify_all() noexcept {}

private:
  // Whether both own the same object and store the same pointer.
  static bool __holds(const P &value, const P &other) noexcept {
    return !value.owner_before(other) && !other.owner_before(value) &&
           __pointer(value) == __pointer(other);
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
  mutable bool locked_ = false;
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
