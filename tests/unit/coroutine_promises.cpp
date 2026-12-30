// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>
#include <coroutine>
#include <cstdio>
#include <cstdlib>
#include <exception>
#include <memory>
#include <new>
#include <string>
#include <tuple>
#include <utility>
#include <vector>
std::vector<std::coroutine_handle<>> ready;
void drain() {
  while (!ready.empty()) {
    auto q = std::exchange(ready, {});
    for (auto h : q)
      h.resume();
  }
}
struct Tick {
  int v = 0;
  bool await_ready() const noexcept { return false; }
  void await_suspend(std::coroutine_handle<> h) const { ready.push_back(h); }
  int await_resume() const noexcept { return v; }
};
struct Noisy {
  const char *n;
  Noisy(const char *n) : n(n) { printf("+%s ", n); }
  Noisy(const Noisy &o) : n(o.n) { printf("c%s ", n); }
  Noisy(Noisy &&o) : n(o.n) { printf("m%s ", n); }
  ~Noisy() { printf("-%s ", n); }
};
struct Job {
  struct promise_type {
    promise_type() = default;
    static void *operator new(std::size_t n) noexcept { return std::malloc(n); }
    static void operator delete(void *p) { std::free(p); }
    static Job get_return_object_on_allocation_failure() { return {}; }
    Job get_return_object() { return {}; }
    std::suspend_never initial_suspend() { return {}; }
    std::suspend_never final_suspend() noexcept { return {}; }
    void return_void() {}
    void unhandled_exception() { std::terminate(); }
  };
};
struct Shared {
  int x = 0;
  std::string s;
  std::vector<int> v{1, 2};
};
Job add(Shared &s, int n) {
  s.x += co_await Tick{n};
  s.s += std::to_string(co_await Tick{n});
  s.v[0] += co_await Tick{n};
  s.v.at(1) = s.x * co_await Tick{1};
  s.v.push_back(co_await Tick{n});
}
struct Chan;
struct ChanTask {
  struct promise_type {
    Chan &c;
    int n;
    promise_type(Chan &c, int n) : c(c), n(n) {}
    promise_type(Chan &c, int n, const Noisy &x) : c(c), n(n) {
      printf("promise(%s) ", x.n);
    }
    ChanTask get_return_object() {
      return {std::coroutine_handle<promise_type>::from_promise(*this)};
    }
    std::suspend_always initial_suspend() { return {}; }
    std::suspend_always final_suspend() noexcept {
      printf("final ");
      return {};
    }
    std::suspend_always yield_value(std::pair<int, const char *> p) {
      printf("yield %d %s ", p.first, p.second);
      return {};
    }
    struct Echo {
      int v;
      bool await_ready() { return true; }
      void await_suspend(std::coroutine_handle<>) {}
      int await_resume() { return v * 2; }
    };
    Echo yield_value(int v) { return {v}; }
    void return_value(std::pair<int, int> p) { n = p.first * p.second; }
    void unhandled_exception() { printf("unhandled "); }
  };
  std::coroutine_handle<promise_type> h;
};
struct Chan {
  int id = 3;
  virtual ~Chan() = default;
  virtual ChanTask run(int n, Noisy x) {
    Noisy local("local");
    co_yield {n, x.n};
    id += co_yield 21;
    co_return {id, n};
  }
  ChanTask thrower(int n) {
    co_yield {n, "t"};
    throw 1;
  }
  static Job stat(int a, int b = 5) {
    printf("stat %d\n", co_await Tick{a + b});
  }
};
template <class T> struct Box {
  T t;
  Job show(T u) {
    co_await Tick{};
    t = t + u;
    puts(t.c_str());
  }
};
template <class... A> Job all(A... a) {
  int sum = (co_await a + ...);
  printf("sum %d\n", sum);
  ((void)(co_await a), ...);
  puts("done");
}
struct Pairs {
  bool await_ready() { return true; }
  void await_suspend(std::coroutine_handle<>) {}
  std::tuple<int, std::string> await_resume() { return {4, "four"}; }
};
auto trailing(const char *n) -> Job {
  auto [i, s] = co_await Pairs{};
  auto &&[j, t] = co_await Pairs{};
  printf("%s %d %s %d %s\n", n, i, s.c_str(), j, t.c_str());
}
Job arrays(std::array<int, 3> a, int (&r)[2]) {
  int loc[2][2] = {{1, 2}, {3, 4}};
  for (auto &row : loc)
    for (int x : row) {
      co_await Tick{};
      a[1] += x;
      r[0] += x;
    }
  printf("%d %d\n", a[1], r[0]);
}
struct SymTask {
  struct promise_type {
    std::coroutine_handle<> cont = std::noop_coroutine();
    int v = 0;
    SymTask get_return_object() {
      return SymTask{std::coroutine_handle<promise_type>::from_promise(*this)};
    }
    std::suspend_always initial_suspend() { return {}; }
    struct F {
      bool await_ready() noexcept { return false; }
      std::coroutine_handle<>
      await_suspend(std::coroutine_handle<promise_type> h) noexcept {
        return h.promise().cont;
      }
      void await_resume() noexcept {}
    };
    F final_suspend() noexcept { return {}; }
    void return_value(int x) { v = x; }
    void unhandled_exception() { std::terminate(); }
  };
  std::coroutine_handle<promise_type> h;
  explicit SymTask(std::coroutine_handle<promise_type> h) : h(h) {}
  SymTask(SymTask &&o) : h(std::exchange(o.h, {})) {}
  ~SymTask() {
    if (h)
      h.destroy();
  }
  bool await_ready() { return false; }
  auto await_suspend(std::coroutine_handle<> c) {
    h.promise().cont = c;
    return h;
  }
  int await_resume() { return h.promise().v; }
};
SymTask depth(int n) {
  if (n == 0)
    co_return 0;
  co_return 1 + co_await depth(n - 1);
}
int main() {
  Shared s;
  add(s, 1);
  add(s, 10);
  drain();
  printf("%d %s %d %d %zu\n", s.x, s.s.c_str(), s.v[0], s.v[1], s.v.size());
  Chan c;
  {
    ChanTask t = c.run(7, Noisy("arg"));
    puts("");
    while (!t.h.done())
      t.h.resume();
    printf("%d %d\n", t.h.promise().n, &t.h.promise().c == &c);
    t.h.destroy();
    puts("");
  }
  {
    ChanTask t = c.run(8, Noisy("arg2"));
    t.h.resume();
    t.h.destroy();
    puts("");
  }
  {
    ChanTask t = c.thrower(8);
    t.h.resume();
    t.h.resume();
    printf("%d\n", t.h.done());
    t.h.destroy();
  }
  Chan::stat(1);
  drain();
  Box<std::string> b{"x"};
  b.show("y");
  drain();
  all(Tick{1}, Tick{2}, Tick{3});
  drain();
  Job (*fp)(const char *) = trailing;
  fp("ptr");
  int r[2] = {5, 6};
  arrays({1, 2, 3}, r);
  drain();
  SymTask d = depth(2000);
  d.h.resume();
  printf("%d\n", d.h.promise().v);
}
