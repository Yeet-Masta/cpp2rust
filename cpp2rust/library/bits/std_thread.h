// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [thread.threads]
#ifndef _GLIBCXX_THREAD_H
#define _GLIBCXX_THREAD_H 1

#include <bits/functional_hash.h>
#include <bits/invoke.h>
#include <bits/std_mutex.h>
#include <bits/unique_ptr.h>
#include <bits/version.h>
#include <iosfwd>
#include <pthread.h>
#include <sched.h>
#include <tuple>
#include <type_traits>
#include <unistd.h>
#if __cplusplus > 201703L
#include <compare>
#endif

// Not a system header, even if one includes it.
# 26 "bits/std_thread.h"
namespace std {
class __cpp2rust_thread_main {
public:
  virtual ~__cpp2rust_thread_main() = default;
  virtual void run() = 0;
};

template <class F, class... Args>
class __cpp2rust_thread_call final : public __cpp2rust_thread_main {
public:
  template <class G, class... Values>
  explicit __cpp2rust_thread_call(G &&f, Values &&...values)
      : f_(std::forward<G>(f)), args_(std::forward<Values>(values)...) {}
  void run() override { call(__cpp2rust_make_indices<sizeof...(Args)>()); }

private:
  template <size_t... I> void call(__cpp2rust_indices<I...>) {
    std::__invoke(std::move(f_), std::move(std::get<I>(args_))...);
  }

  F f_;
  tuple<Args...> args_;
};

inline void *__cpp2rust_run_thread(void *main) {
  unique_ptr<__cpp2rust_thread_main> owner(
      static_cast<__cpp2rust_thread_main *>(main));
  owner->run();
  return nullptr;
}

class thread {
public:
  typedef pthread_t native_handle_type;

  class id {
  public:
    id() noexcept : thread_() {}
    explicit id(pthread_t thread) noexcept : thread_(thread) {}

    friend bool operator==(id a, id b) noexcept {
      return a.thread_ == b.thread_;
    }
#if __cplusplus > 201703L
    friend strong_ordering operator<=>(id a, id b) noexcept {
      return a.thread_ <=> b.thread_;
    }
#else
    friend bool operator!=(id a, id b) noexcept { return !(a == b); }
    friend bool operator<(id a, id b) noexcept { return a.thread_ < b.thread_; }
    friend bool operator>(id a, id b) noexcept { return b < a; }
    friend bool operator<=(id a, id b) noexcept { return !(b < a); }
    friend bool operator>=(id a, id b) noexcept { return !(a < b); }
#endif
    template <class CharT, class Traits>
    friend basic_ostream<CharT, Traits> &
    operator<<(basic_ostream<CharT, Traits> &os, id value) {
      if (value.thread_ == pthread_t()) {
        return os << "thread::id of a non-executing thread";
      }
      return os << value.thread_;
    }

  private:
    friend class thread;
    friend struct hash<id>;

    pthread_t thread_;
  };

  thread() noexcept = default;
  template <class F, class... Args,
            class = typename enable_if<!is_same<
                typename remove_cv<typename remove_reference<F>::type>::type,
                thread>::value>::type>
  explicit thread(F &&f, Args &&...args) {
    unique_ptr<__cpp2rust_thread_main> main(
        new __cpp2rust_thread_call<typename decay<F>::type,
                                   typename decay<Args>::type...>(
            std::forward<F>(f), std::forward<Args>(args)...));
    __cpp2rust_check_thread(pthread_create(&id_.thread_, nullptr,
                                           __cpp2rust_run_thread, main.get()));
    main.release();
  }
  thread(const thread &) = delete;
  thread(thread &&other) noexcept { swap(other); }
  ~thread() {
    if (joinable()) {
      std::terminate();
    }
  }
  thread &operator=(const thread &) = delete;
  thread &operator=(thread &&other) noexcept {
    if (joinable()) {
      std::terminate();
    }
    swap(other);
    return *this;
  }

  void swap(thread &other) noexcept { std::swap(id_, other.id_); }
  bool joinable() const noexcept { return !(id_ == id()); }
  void join() {
    __cpp2rust_check_thread(joinable() ? pthread_join(id_.thread_, nullptr)
                                       : EINVAL);
    id_ = id();
  }
  void detach() {
    __cpp2rust_check_thread(joinable() ? pthread_detach(id_.thread_) : EINVAL);
    id_ = id();
  }
  id get_id() const noexcept { return id_; }
  native_handle_type native_handle() { return id_.thread_; }
  static unsigned hardware_concurrency() noexcept {
    return sysconf(_SC_NPROCESSORS_ONLN);
  }

private:
  id id_;
};
inline void swap(thread &a, thread &b) noexcept { a.swap(b); }

template <> struct hash<thread::id> {
  typedef size_t result_type;
  typedef thread::id argument_type;
  size_t operator()(const thread::id &id) const noexcept {
    return hash<pthread_t>()(id.thread_);
  }
};

namespace this_thread {
inline thread::id get_id() noexcept { return thread::id(pthread_self()); }
inline void yield() noexcept { sched_yield(); }
} // namespace this_thread
} // namespace std
#endif
