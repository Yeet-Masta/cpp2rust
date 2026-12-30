// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <coroutine>
#include <cstdio>
#include <functional>
#include <iostream>
#include <map>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <vector>
std::vector<std::coroutine_handle<>> ready;
template <class T> struct Later {
  T v;
  bool await_ready() { return false; }
  void await_suspend(std::coroutine_handle<> h) { ready.push_back(h); }
  T await_resume() { return std::move(v); }
};
template <class T> Later<T> later(T v) { return {std::move(v)}; }
struct Job {
  struct promise_type {
    Job get_return_object() { return {}; }
    std::suspend_never initial_suspend() { return {}; }
    std::suspend_never final_suspend() noexcept { return {}; }
    void return_void() {}
    void unhandled_exception() { std::terminate(); }
  };
};
struct P {
  int x;
  std::string s;
};
struct V {
  virtual int f(int a, std::string b) { return a + (int)b.size(); }
  virtual ~V() = default;
};
struct W : V {
  int f(int a, std::string b) override { return a * (int)b.size(); }
};
int three(int a, int b, int c) { return a * 100 + b * 10 + c; }
Job exprs() {
  std::vector<int> v;
  v.push_back(co_await later(3));
  v.push_back(4);
  v[co_await later(1)] = 5;
  v[0] += co_await later(10);
  printf("%d %d\n", v[0], v[1]);
  std::map<std::string, int> m;
  m[co_await later(std::string("k"))] = co_await later(6);
  m["k"]++;
  std::cout << m["k"] << ' ' << co_await later(std::string("str"))
            << (co_await later(P{1, "ps"})).s << '\n';
  printf("%s %d\n", (co_await later(std::string("cstr"))).c_str(),
         three(1, co_await later(2), co_await later(3)));
  P p{co_await later(8), co_await later(std::string("agg"))};
  p.x = co_await later(9) + p.x;
  p.s += co_await later(std::string("+"));
  printf("%d %s\n", p.x, p.s.c_str());
  std::unique_ptr<V> w = std::make_unique<W>();
  printf("%d\n", w->f(co_await later(7), co_await later(std::string("four"))));
  auto up = co_await later(std::make_unique<int>(11));
  *up += co_await later(1);
  printf("%d\n", *up);
  int arr[3] = {co_await later(1), 2, co_await later(3)};
  int *q = arr;
  *q++ = co_await later(20);
  printf("%d %d %d %d\n", arr[0], arr[1], arr[2], int(q - arr));
  for (int i = co_await later(0); i < co_await later(2); i += co_await later(1))
    printf("i%d ", i);
  for (auto &x : co_await later(std::vector<int>{1, 2, 3}))
    printf("x%d ", x + co_await later(1));
  puts("");
  if (int k = co_await later(5); k > 4)
    printf("k %d\n", k);
  if (std::string t = co_await later(std::string("t"));
      t == co_await later(std::string("t")))
    puts("same");
  std::string joined = (co_await later(std::string("a"))) + "b" +
                       (co_await later(std::string("c")));
  puts(joined.c_str());
  auto fn = [a = co_await later(2)](int b) { return a * b; };
  printf("%d\n", fn(co_await later(21)));
  auto *raw = new P{co_await later(1), "heap"};
  raw->x <<= co_await later(3);
  printf("%d %s\n", raw->x, raw->s.c_str());
  delete raw;
  std::function<int(int)> sf = [&](int z) { return z + v[0]; };
  printf("%d\n", sf(co_await later(1)));
  printf("%zu\n", std::count(v.begin(), v.end(), co_await later(13)));
  bool b = co_await later(false) || co_await later(true);
  bool c = co_await later(false) && co_await later(true);
  printf("%d %d %d\n", b, c, (co_await later(1), co_await later(2)));
  const std::string &ref = co_await later(std::string("extended"));
  co_await later(0);
  puts(ref.c_str());
  std::string *ps = &joined;
  ps->append(co_await later(std::string("!"))).append("?");
  puts(ps->c_str());
  puts(std::string(co_await later(3), 'z').c_str());
  struct Loc {
    int a, b;
    Loc(int a, int b) : a(a), b(b) {}
    ~Loc() { printf("~%d%d\n", a, b); }
  } loc(co_await later(4), co_await later(5));
  (co_await later(std::make_shared<Loc>(6, 7)))->a = co_await later(9);
}
std::mutex mu;
struct OnThread {
  std::vector<std::thread> &ts;
  bool await_ready() { return false; }
  void await_suspend(std::coroutine_handle<> h) {
    ts.emplace_back([h] { h.resume(); });
  }
  void await_resume() {}
};
Job hop(std::vector<std::thread> &ts, int &out, std::string s) {
  int n = 5;
  co_await OnThread{ts};
  {
    std::lock_guard l(mu);
    out += n + (int)s.size();
  }
}
int main() {
  exprs();
  while (!ready.empty()) {
    auto h = ready.back();
    ready.pop_back();
    h.resume();
  }
  std::vector<std::thread> ts;
  int out = 0;
  hop(ts, out, "abc");
  ts[0].join();
  printf("%d\n", out);
}
