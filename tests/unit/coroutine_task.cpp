// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <coroutine>
#include <cstdio>
#include <exception>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

struct Log {
  std::string s;
  Log(std::string s) : s(std::move(s)) { printf("+%s\n", this->s.c_str()); }
  Log(Log &&o) : s(std::move(o.s)) { o.s = "moved"; }
  Log(const Log &o) : s(o.s + "'") {}
  ~Log() { printf("-%s\n", s.c_str()); }
};

template <class T> struct Task;
struct PromiseBase {
  std::coroutine_handle<> continuation = std::noop_coroutine();
  std::exception_ptr error;
  struct Final {
    bool await_ready() noexcept { return false; }
    template <class P>
    std::coroutine_handle<> await_suspend(std::coroutine_handle<P> h) noexcept {
      return h.promise().continuation;
    }
    void await_resume() noexcept {}
  };
  std::suspend_always initial_suspend() { return {}; }
  Final final_suspend() noexcept { return {}; }
  void unhandled_exception() { error = std::current_exception(); }
};
template <class T> struct Promise : PromiseBase {
  T value{};
  Task<T> get_return_object();
  template <class U> void return_value(U &&v) { value = std::forward<U>(v); }
  T result() {
    if (error)
      std::rethrow_exception(error);
    return std::move(value);
  }
};
template <> struct Promise<void> : PromiseBase {
  Task<void> get_return_object();
  void return_void() {}
  void result() {
    if (error)
      std::rethrow_exception(error);
  }
};
template <class T> struct [[nodiscard]] Task {
  using promise_type = Promise<T>;
  std::coroutine_handle<promise_type> h;
  explicit Task(std::coroutine_handle<promise_type> h) : h(h) {}
  Task(Task &&o) noexcept : h(std::exchange(o.h, nullptr)) {}
  ~Task() {
    if (h)
      h.destroy();
  }
  struct Awaiter {
    std::coroutine_handle<promise_type> h;
    bool await_ready() { return h.done(); }
    std::coroutine_handle<> await_suspend(std::coroutine_handle<> c) {
      h.promise().continuation = c;
      return h;
    }
    T await_resume() { return h.promise().result(); }
  };
  Awaiter operator co_await() && { return Awaiter{h}; }
  T get() {
    h.resume();
    return h.promise().result();
  }
};
template <class T> Task<T> Promise<T>::get_return_object() {
  return Task<T>(std::coroutine_handle<Promise>::from_promise(*this));
}
Task<void> Promise<void>::get_return_object() {
  return Task<void>(std::coroutine_handle<Promise>::from_promise(*this));
}

Task<int> add(int a, int b) { co_return a + b; }
Task<std::string> greet(Log who, const std::string &how) {
  Log local("local");
  int n = co_await add(1, 2);
  co_return how + " " + who.s + " " + std::to_string(n);
}
Task<int> fail(int i) {
  if (i > 2)
    throw std::runtime_error("bad " + std::to_string(i));
  co_return i;
}
Task<int> sum() {
  int total = 0;
  for (int i = 0; i < 5; ++i) {
    try {
      Log l("try");
      total += co_await fail(i);
      if (i == 1)
        continue;
      printf("got %d\n", total);
    } catch (const std::exception &e) {
      printf("caught %s\n", e.what());
      if (i == 4)
        break;
    }
  }
  co_return total;
}
Task<void> all() {
  std::string s = co_await greet(Log("bob"), "hi");
  printf("%s\n", s.c_str());
  printf("%d\n", co_await add(co_await add(1, 2), co_await add(3, 4)));
  printf("sum %d\n", co_await sum());
  co_await fail(7);
}
int main() {
  try {
    all().get();
  } catch (std::runtime_error &e) {
    printf("main %s\n", e.what());
  }
  {
    auto t = greet(Log("unused"), "x");
  }
  long n = 0;
  auto many = [](long count) -> Task<long> {
    long r = 0;
    for (long i = 0; i < count; ++i)
      r += co_await add(i, 1);
    co_return r;
  };
  printf("%ld\n", many(20000).get());
}
