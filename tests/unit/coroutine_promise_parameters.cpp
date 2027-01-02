// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Promises that are initialized with the parameters.

#include <coroutine>
#include <cstdio>
#include <exception>
#include <optional>
#include <string>
#include <utility>
#include <vector>

template <class T> struct Task {
  struct promise_type {
    T value{};
    std::vector<int> log = {7};
    std::coroutine_handle<> next = std::noop_coroutine();
    Task get_return_object() {
      return Task{std::coroutine_handle<promise_type>::from_promise(*this)};
    }
    std::suspend_always initial_suspend() noexcept { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    void return_value(T x) { value = std::move(x); }
    std::suspend_always yield_value(T x) {
      value = std::move(x);
      log.push_back(1);
      return {};
    }
    void unhandled_exception() { std::terminate(); }
  };
  std::coroutine_handle<promise_type> handle;
  ~Task() { handle.destroy(); }
  T get() {
    handle.resume();
    return handle.promise().value;
  }
};
struct Named {
  struct promise_type {
    std::string name;
    promise_type(const std::string &name, int count)
        : name(name + std::to_string(count)) {}
    promise_type() : name("none") {}
    Named get_return_object() {
      return Named{std::coroutine_handle<promise_type>::from_promise(*this)};
    }
    std::suspend_never initial_suspend() noexcept { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    void return_void() {}
    void unhandled_exception() {}
  };
  std::coroutine_handle<promise_type> handle;
};
Task<int> twice(int x) { co_return x * 2; }
Task<std::string> join(std::string a, const char *b) {
  co_yield a + "...";
  co_return a + b;
}
Named named(std::string, int) { co_return; }
Named unnamed(double) { co_return; }
struct Counted {
  struct promise_type {
    int start;
    explicit promise_type(const int &start, double &) : start(start) {}
    Counted get_return_object() { return {start}; }
    std::suspend_never initial_suspend() noexcept { return {}; }
    std::suspend_never final_suspend() noexcept { return {}; }
    void return_void() {}
    void unhandled_exception() {}
  };
  int start;
};
Counted counted(int start, double) {
  ++start;
  co_return;
}
int main() {
  printf("%d\n", counted(5, 1.0).start);
  auto t = twice(4);
  printf("%d %zu", t.handle.promise().value, t.handle.promise().log.size());
  printf(" %d\n", t.get());
  auto j = join("a", "b");
  printf("[%s]", j.handle.promise().value.c_str());
  printf(" %s", j.get().c_str());
  printf(" %s %zu\n", j.get().c_str(), j.handle.promise().log.size());
  auto n = named("n", 3);
  auto u = unnamed(1);
  printf("%s %s\n", n.handle.promise().name.c_str(),
         u.handle.promise().name.c_str());
  n.handle.destroy();
  u.handle.destroy();
}
