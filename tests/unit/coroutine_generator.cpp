// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <coroutine>
#include <cstdio>
#include <utility>
struct Gen {
  struct promise_type {
    int v;
    Gen get_return_object() {
      return Gen(std::coroutine_handle<promise_type>::from_promise(*this));
    }
    std::suspend_always initial_suspend() { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    std::suspend_always yield_value(int x) {
      v = x;
      return {};
    }
    void return_void() {}
    void unhandled_exception() {}
  };
  std::coroutine_handle<promise_type> h;
  explicit Gen(std::coroutine_handle<promise_type> h) : h(h) {}
  Gen(Gen &&o) : h(std::exchange(o.h, nullptr)) {}
  ~Gen() {
    if (h)
      h.destroy();
  }
  bool next() {
    h.resume();
    return !h.done();
  }
};
struct T {
  const char *n;
  T(const char *n) : n(n) { printf("+%s ", n); }
  ~T() { printf("-%s ", n); }
};
Gen g(int n) {
  T t("t");
  for (int i = 0; i < n; i++)
    co_yield i;
}
int main() {
  {
    Gen x = g(3);
    while (x.next())
      printf("%d ", x.h.promise().v);
    printf("\n");
  }
  {
    Gen x = g(3);
    x.next();
  }
  printf("\n");
}
