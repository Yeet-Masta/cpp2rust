// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [futures.state]
#ifndef _CPP2RUST_THREAD_EXIT_H
#define _CPP2RUST_THREAD_EXIT_H 1

#include <bits/shared_ptr.h>
#include <bits/std_mutex.h>

// Not a system header, even if one includes it.
# 14 "bits/cpp2rust_thread_exit.h"
namespace std {
class __cpp2rust_thread_exit_action {
public:
  virtual ~__cpp2rust_thread_exit_action() = default;
  virtual void run() = 0;

  __cpp2rust_thread_exit_action *next = nullptr;
};

template <class F>
class __cpp2rust_thread_exit_call final : public __cpp2rust_thread_exit_action {
public:
  explicit __cpp2rust_thread_exit_call(F &&f) : f_(std::move(f)) {}
  void run() override { f_(); }

private:
  F f_;
};

struct __cpp2rust_thread_exit_actions {
  ~__cpp2rust_thread_exit_actions() {
    while (first != nullptr) {
      __cpp2rust_thread_exit_action *action = first;
      first = action->next;
      action->run();
      delete action;
    }
  }

  __cpp2rust_thread_exit_action *first = nullptr;
};

// Calls f after the destructors of the thread_local variables made after.
template <class F> void __cpp2rust_at_thread_exit(F f) {
  static thread_local __cpp2rust_thread_exit_actions actions;
  __cpp2rust_thread_exit_action *action =
      new __cpp2rust_thread_exit_call<F>(std::move(f));
  action->next = actions.first;
  actions.first = action;
}
} // namespace std
#endif
