// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <coroutine>
#include <cstdio>
#include <deque>
#include <iterator>
#include <optional>
#include <stdexcept>
#include <string>
#include <tuple>
#include <vector>
template <class T> class Generator {
public:
  struct promise_type {
    const T *value;
    std::exception_ptr e;
    Generator get_return_object() {
      return Generator{Handle::from_promise(*this)};
    }
    std::suspend_always initial_suspend() noexcept { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    std::suspend_always yield_value(const T &v) noexcept {
      value = std::addressof(v);
      return {};
    }
    void return_void() {}
    void unhandled_exception() { throw; }
    void await_transform() = delete;
  };
  using Handle = std::coroutine_handle<promise_type>;
  class iterator {
  public:
    using value_type = T;
    using difference_type = std::ptrdiff_t;
    explicit iterator(Handle h) : h(h) {}
    iterator &operator++() {
      h.resume();
      return *this;
    }
    const T &operator*() const { return *h.promise().value; }
    bool operator==(std::default_sentinel_t) const { return h.done(); }

  private:
    Handle h;
  };
  iterator begin() {
    h.resume();
    return iterator{h};
  }
  std::default_sentinel_t end() { return {}; }
  Generator(const Generator &) = delete;
  ~Generator() { h.destroy(); }

private:
  explicit Generator(Handle h) : h(h) {}
  Handle h;
};
template <class T> Generator<T> iota(T from, T to) {
  for (; from != to; ++from)
    co_yield from;
}
struct Node {
  int v;
  Node *l, *r;
};
Generator<int> walk(Node *n) {
  if (!n)
    co_return;
  for (int v : walk(n->l))
    co_yield v;
  co_yield n->v;
  for (int v : walk(n->r))
    co_yield v;
}
Generator<std::string> words(std::vector<std::string> v) {
  for (auto &w : v)
    co_yield w + ".";
  throw std::runtime_error("out of words");
}
struct Scheduler {
  std::deque<std::coroutine_handle<>> ready;
  auto next() {
    struct A {
      Scheduler &s;
      bool await_ready() { return false; }
      void await_suspend(std::coroutine_handle<> h) { s.ready.push_back(h); }
      void await_resume() {}
    };
    return A{*this};
  }
  void run() {
    while (!ready.empty()) {
      auto h = ready.front();
      ready.pop_front();
      h.resume();
    }
  }
};
struct Detached {
  struct promise_type {
    Detached get_return_object() { return {}; }
    std::suspend_never initial_suspend() { return {}; }
    std::suspend_never final_suspend() noexcept { return {}; }
    void return_void() {}
    void unhandled_exception() {
      try {
        throw;
      } catch (std::exception &e) {
        printf("unhandled %s\n", e.what());
      }
    }
  };
};
struct ThrowsInSuspend {
  bool await_ready() { return false; }
  void await_suspend(std::coroutine_handle<>) {
    throw std::logic_error("suspend");
  }
  bool await_resume() { return true; }
};
struct Truth {
  bool b;
  bool await_ready() { return true; }
  void await_suspend(std::coroutine_handle<>) {}
  bool await_resume() { return b; }
};
Detached worker(Scheduler &s, int id, int n) {
  int left = n;
again:
  co_await s.next();
  printf("worker %d left %d\n", id, left);
  if (--left > 0)
    goto again;
  if (co_await Truth{id == 1} && !co_await Truth{false})
    printf("yes %d\n", id);
  while (co_await Truth{left++ < 1})
    co_await s.next();
  int r = co_await Truth{true} ? 5 : co_await Truth{false} ? 6 : 7;
  printf("%d r %d\n", id, r);
  try {
    co_await ThrowsInSuspend{};
  } catch (std::logic_error &e) {
    printf("%s\n", e.what());
  }
  do {
    co_await s.next();
    if (left > 3)
      break;
    left++;
  } while (true);
  switch (id) {
  case 1:
    co_await s.next();
    [[fallthrough]];
  case 2:
    printf("case 2 (%d)\n", id);
    break;
  default:
    co_return;
  }
  throw std::runtime_error("end " + std::to_string(id));
}
struct Opt : std::optional<int> {
  struct promise_type {
    Opt *self = nullptr;
    struct Ret {
      promise_type &p;
      std::optional<int> v;
      Ret(promise_type &p) : p(p) { p.ret = &v; }
      Ret(const Ret &) = delete;
      ~Ret() {}
      operator std::optional<int>() { return v; }
    };
    std::optional<int> *ret;
    Ret get_return_object() { return Ret(*this); }
    std::suspend_never initial_suspend() { return {}; }
    std::suspend_never final_suspend() noexcept { return {}; }
    void return_value(int v) { *ret = v; }
    void unhandled_exception() {}
  };
};
struct OptAwait {
  std::optional<int> o;
  bool await_ready() { return o.has_value(); }
  void await_suspend(std::coroutine_handle<> h) { h.destroy(); }
  int await_resume() { return *o; }
};
template <class... A> struct std::coroutine_traits<std::optional<int>, A...> {
  using promise_type = Opt::promise_type;
};
OptAwait operator co_await(std::optional<int> o) { return {o}; }
std::optional<int> addopt(std::optional<int> a, std::optional<int> b) {
  co_return co_await a + co_await b;
}
int main() {
  for (int i : iota(1, 5))
    printf("%d ", i);
  Node a{1, 0, 0}, c{3, 0, 0}, b{2, &a, &c};
  for (int i : walk(&b))
    printf("%d ", i);
  puts("");
  try {
    for (auto &w : words({"x", "yy"}))
      puts(w.c_str());
  } catch (std::exception &e) {
    puts(e.what());
  }
  Scheduler s;
  worker(s, 1, 2);
  worker(s, 2, 3);
  worker(s, 3, 1);
  s.run();
  auto r = addopt(1, 2);
  printf("%d %d\n", r.has_value(), r.value_or(-1));
  r = addopt(1, std::nullopt);
  printf("%d\n", r.has_value());
  auto g = [&s](auto x, auto... rest) -> Detached {
    co_await s.next();
    printf("generic %d %zu\n", int(x), sizeof...(rest));
    auto [p, q] = std::tuple(x, 2);
    co_await s.next();
    printf("%d %d\n", int(p), q);
  };
  g(1.5);
  g('a', 1, 2);
  s.run();
}
