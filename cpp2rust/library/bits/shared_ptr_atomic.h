// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [depr.util.smartptr.shared.atomic]. The translated programs have a single
// thread.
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
} // namespace std
#endif
