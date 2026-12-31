// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Coroutines that await others, and generators that throw.

#include <coroutine>
#include <cstdio>
#include <exception>
#include <string>
#include <utility>
#include <vector>
template <class T> struct Gen {
  struct promise_type {
    T v;
    std::exception_ptr e;
    Gen get_return_object() {
      return Gen{std::coroutine_handle<promise_type>::from_promise(*this)};
    }
    std::suspend_always initial_suspend() noexcept { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    template <class U> std::suspend_always yield_value(U &&u) {
      v = std::forward<U>(u);
      return {};
    }
    void return_void() {}
    void unhandled_exception() { e = std::current_exception(); }
  };
  std::coroutine_handle<promise_type> h;
  explicit Gen(std::coroutine_handle<promise_type> h) : h(h) {}
  Gen(Gen &&o) : h(std::exchange(o.h, {})) {}
  ~Gen() {
    if (h)
      h.destroy();
  }
  bool next() {
    h.resume();
    if (h.promise().e)
      std::rethrow_exception(h.promise().e);
    return !h.done();
  }
  T &get() { return h.promise().v; }
};
struct Tr {
  std::string n;
  ~Tr() { std::printf("~%s ", n.c_str()); }
};
Gen<std::string> words(std::vector<std::string> v, Tr p) {
  Tr l{"local"};
  for (auto &s : v) {
    Tr in{s};
    co_yield s + "!";
  }
  throw 5;
}
struct Task {
  struct promise_type {
    int r = 0;
    std::coroutine_handle<> cont;
    Task get_return_object() {
      return {std::coroutine_handle<promise_type>::from_promise(*this)};
    }
    std::suspend_always initial_suspend() noexcept { return {}; }
    struct Fin {
      bool await_ready() noexcept { return false; }
      std::coroutine_handle<>
      await_suspend(std::coroutine_handle<promise_type> h) noexcept {
        return h.promise().cont ? h.promise().cont : std::noop_coroutine();
      }
      void await_resume() noexcept {}
    };
    Fin final_suspend() noexcept { return {}; }
    void return_value(int x) { r = x; }
    void unhandled_exception() { std::terminate(); }
  };
  std::coroutine_handle<promise_type> h;
  bool await_ready() { return false; }
  std::coroutine_handle<> await_suspend(std::coroutine_handle<> c) {
    h.promise().cont = c;
    return h;
  }
  int await_resume() {
    int r = h.promise().r;
    h.destroy();
    return r;
  }
};
Task leaf(int x) { co_return x * 2; }
Task mid(int n) {
  int s = 0;
  for (int i = 0; i < n; ++i)
    s += co_await leaf(i);
  co_return s;
}
struct Obj {
  int k = 7;
  Task m(int a) {
    auto lam = [this](int b) -> Task { co_return b + k; };
    co_return co_await lam(a) + k;
  }
};
int main() {
  {
    auto g = words({"a", "b"}, Tr{"param"});
    try {
      while (g.next())
        std::printf("%s ", g.get().c_str());
    } catch (int i) {
      std::printf("| %d\n", i);
    }
  }
  std::puts("");
  {
    auto g = words({"c", "d"}, Tr{"q"});
    g.next();
  }
  std::puts("");
  auto t = mid(5);
  t.h.resume();
  std::printf("%d\n", t.h.promise().r);
  t.h.destroy();
  Obj o;
  auto u = o.m(1);
  u.h.resume();
  std::printf("%d\n", u.h.promise().r);
  u.h.destroy();
  return 0;
}
