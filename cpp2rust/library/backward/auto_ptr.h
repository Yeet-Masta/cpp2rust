// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [depr.auto.ptr] of C++11.
#ifndef _BACKWARD_AUTO_PTR_H
#define _BACKWARD_AUTO_PTR_H 1

#include <bits/c++config.h>

// Not a system header, even if one includes it.
# 13 "backward/auto_ptr.h"
namespace std {
template <class T> struct auto_ptr_ref {
  T *pointer;
  explicit auto_ptr_ref(T *p) : pointer(p) {}
};

template <class T> class auto_ptr {
public:
  typedef T element_type;

  explicit auto_ptr(T *p = 0) throw() : pointer_(p) {}
  auto_ptr(auto_ptr &other) throw() : pointer_(other.release()) {}
  template <class U>
  auto_ptr(auto_ptr<U> &other) throw() : pointer_(other.release()) {}
  auto_ptr(auto_ptr_ref<T> other) throw() : pointer_(other.pointer) {}
  ~auto_ptr() { delete pointer_; }

  auto_ptr &operator=(auto_ptr &other) throw() {
    reset(other.release());
    return *this;
  }
  template <class U> auto_ptr &operator=(auto_ptr<U> &other) throw() {
    reset(other.release());
    return *this;
  }
  auto_ptr &operator=(auto_ptr_ref<T> other) throw() {
    reset(other.pointer);
    return *this;
  }

  T &operator*() const throw() { return *pointer_; }
  T *operator->() const throw() { return pointer_; }
  T *get() const throw() { return pointer_; }
  T *release() throw() {
    T *p = pointer_;
    pointer_ = 0;
    return p;
  }
  void reset(T *p = 0) throw() {
    if (p != pointer_) {
      delete pointer_;
      pointer_ = p;
    }
  }

  template <class U> operator auto_ptr_ref<U>() throw() {
    return auto_ptr_ref<U>(release());
  }
  template <class U> operator auto_ptr<U>() throw() {
    return auto_ptr<U>(release());
  }

private:
  T *pointer_;
};
} // namespace std
#endif
