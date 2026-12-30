// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <coroutine>
#include <cstdio>
#include <functional>
#include <map>
#include <memory>
#include <string>
#include <unordered_set>
#include <vector>

struct Fire {
  struct promise_type {
    Fire get_return_object() { return {}; }
    std::suspend_never initial_suspend() { return {}; }
    std::suspend_never final_suspend() noexcept { return {}; }
    void return_void() {}
    void unhandled_exception() { throw; }
  };
};
std::vector<std::coroutine_handle<>> queue;
struct Yield {
  bool really;
  bool await_ready() const { return false; }
  bool await_suspend(std::coroutine_handle<> h) {
    if (really)
      queue.push_back(h);
    return really;
  }
  int await_resume() { return really ? 1 : 2; }
};
struct Ref {
  int &r;
  bool await_ready() const { return true; }
  void await_suspend(std::coroutine_handle<>) {}
  int &await_resume() { return r; }
};
struct Str {
  std::string s;
  bool await_ready() const { return false; }
  void await_suspend(std::coroutine_handle<> h) { queue.push_back(h); }
  std::string await_resume() { return s + "!"; }
};
struct Big {
  Big(int i) : v(i) { printf("Big %d\n", i); }
  Big(const Big &) = delete;
  ~Big() { printf("~Big %d\n", v); }
  int v;
};
struct MakeBig {
  bool await_ready() const { return true; }
  void await_suspend(std::coroutine_handle<>) {}
  Big await_resume() { return Big(9); }
};
Fire run(const char *name, std::unique_ptr<int> p) {
  int x = co_await Yield{true};
  printf("%s %d\n", name, x);
  x = co_await Yield{false};
  printf("%s %d\n", name, x);
  co_await Ref{ *p} = 42;
  ++co_await Ref{*p};
  printf("%s %d\n", name, *p);
  auto &r = co_await Ref{*p};
  r++;
  std::string s = co_await Str{"abc"};
  printf("%s %s %d %zu\n", name, s.c_str(), *p, (co_await Str{"xy"}).size());
  Big b = co_await MakeBig{};
  printf("%d\n", b.v + (co_await MakeBig{}).v);
}
struct Obj {
  int base = 100;
  Fire member(int n) {
    for (int i = 0; i < n; i++) {
      co_await Yield{true};
      base += i;
    }
    printf("base %d\n", base);
  }
};
void drain() {
  while (!queue.empty()) {
    auto q = std::move(queue);
    queue.clear();
    for (auto h : q)
      h.resume();
  }
}
struct Counter {
  struct promise_type {
    int seen = 0;
    int arg;
    promise_type(int a, std::string &s) : arg(a) { s += "ctor"; }
    std::coroutine_handle<promise_type> get_return_object() {
      return std::coroutine_handle<promise_type>::from_promise(*this);
    }
    std::suspend_never initial_suspend() { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    void return_value(int v) { seen = v; }
    void unhandled_exception() {}
    auto await_transform(int v) {
      seen += v * arg;
      return std::suspend_always{};
    }
    template <class T> T &&await_transform(T &&t) { return (T &&)t; }
    std::suspend_always yield_value(int v) {
      seen = -v;
      return {};
    }
  };
  std::coroutine_handle<promise_type> h;
  Counter(std::coroutine_handle<promise_type> h) : h(h) {}
};
Counter count(int, std::string &s) {
  co_await 5;
  co_yield 3;
  switch (co_await Yield{false}) {
  case 1:
    co_return 1;
  case 2:
    s += "two";
    break;
  }
  co_return int(s.size());
}
int main() {
  run("a", std::make_unique<int>(1));
  run("b", std::make_unique<int>(2));
  Obj o;
  o.member(4);
  drain();
  std::string s;
  Counter c = count(10, s);
  printf("%s %d\n", s.c_str(), c.h.promise().seen);
  c.h();
  printf("%d %d\n", c.h.promise().seen, c.h.done());
  c.h.resume();
  printf("%d %d\n", c.h.promise().seen, c.h.done());
  std::coroutine_handle<> any = c.h;
  printf("%d %d %d\n", any == c.h, any == nullptr, bool(any));
  auto back =
      std::coroutine_handle<Counter::promise_type>::from_address(any.address());
  printf("%d\n", back.promise().arg);
  std::unordered_set<std::coroutine_handle<>> set{any, back};
  printf("%zu\n", set.size());
  any.destroy();
  int captured = 7;
  auto l = [&captured, k = 3](int a) -> Fire {
    co_await Yield{true};
    captured += a * k;
  };
  l(2);
  l(3);
  drain();
  printf("%d\n", captured);
  try {
    [](int z) -> Fire {
      Big b(z);
      throw z;
      co_return;
    }(5);
  } catch (int i) {
    printf("thrown %d\n", i);
  }
  std::noop_coroutine().resume();
  printf("%d\n", std::noop_coroutine().done());
}
