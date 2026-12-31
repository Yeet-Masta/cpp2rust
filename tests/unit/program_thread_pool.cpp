// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <atomic>
#include <chrono>
#include <condition_variable>
#include <functional>
#include <future>
#include <iostream>
#include <mutex>
#include <numeric>
#include <optional>
#include <queue>
#include <shared_mutex>
#include <stdexcept>
#include <string>
#include <thread>
#include <type_traits>
#include <unordered_map>
#include <vector>
class Pool {
  std::vector<std::thread> ws_;
  std::queue<std::function<void()>> q_;
  std::mutex m_;
  std::condition_variable cv_;
  bool stop_ = false;

public:
  explicit Pool(unsigned n) {
    for (unsigned i = 0; i < n; ++i)
      ws_.emplace_back([this] {
        for (;;) {
          std::function<void()> f;
          {
            std::unique_lock<std::mutex> l(m_);
            cv_.wait(l, [this] { return stop_ || !q_.empty(); });
            if (stop_ && q_.empty())
              return;
            f = std::move(q_.front());
            q_.pop();
          }
          f();
        }
      });
  }
  template <class F, class... A>
  auto submit(F &&f, A &&...a) -> std::future<std::invoke_result_t<F, A...>> {
    using R = std::invoke_result_t<F, A...>;
    auto t = std::make_shared<std::packaged_task<R()>>(
        std::bind(std::forward<F>(f), std::forward<A>(a)...));
    auto r = t->get_future();
    {
      std::lock_guard<std::mutex> l(m_);
      if (stop_)
        throw std::runtime_error("stopped");
      q_.emplace([t] { (*t)(); });
    }
    cv_.notify_one();
    return r;
  }
  ~Pool() {
    {
      std::lock_guard<std::mutex> l(m_);
      stop_ = true;
    }
    cv_.notify_all();
    for (auto &w : ws_)
      w.join();
  }
};
template <class T> class Channel {
  std::queue<T> q_;
  mutable std::mutex m_;
  std::condition_variable cv_;
  bool closed_ = false;

public:
  void send(T v) {
    std::scoped_lock l(m_);
    q_.push(std::move(v));
    cv_.notify_one();
  }
  void close() {
    std::scoped_lock l(m_);
    closed_ = true;
    cv_.notify_all();
  }
  std::optional<T> recv() {
    std::unique_lock l(m_);
    cv_.wait(l, [&] { return closed_ || !q_.empty(); });
    if (q_.empty())
      return std::nullopt;
    T v = std::move(q_.front());
    q_.pop();
    return v;
  }
};
class Cache {
  mutable std::shared_mutex m_;
  std::unordered_map<int, long> c_;
  std::atomic<int> miss_{0};

public:
  long get(int n) {
    {
      std::shared_lock l(m_);
      if (auto it = c_.find(n); it != c_.end())
        return it->second;
    }
    ++miss_;
    long v = 1;
    for (int i = 2; i <= n; ++i)
      v *= i;
    std::unique_lock l(m_);
    return c_.try_emplace(n, v).first->second;
  }
  size_t size() const {
    std::shared_lock l(m_);
    return c_.size();
  }
};
int main() {
  {
    Pool p(3);
    std::vector<std::future<int>> fs;
    for (int i = 0; i < 8; ++i)
      fs.push_back(p.submit([](int a, int b) { return a * b; }, i, i + 1));
    int s = 0;
    for (auto &f : fs)
      s += f.get();
    std::cout << s << '\n';
    auto bad =
        p.submit([]() -> std::string { throw std::logic_error("boom"); });
    try {
      bad.get();
    } catch (const std::exception &e) {
      std::cout << e.what() << '\n';
    }
    auto str =
        p.submit([](std::string a, const std::string &b) { return a + b; },
                 "con", std::string("cat"));
    std::cout << str.get() << '\n';
  }
  Channel<std::string> ch;
  std::thread prod([&ch] {
    for (int i = 0; i < 4; ++i)
      ch.send("m" + std::to_string(i));
    ch.close();
  });
  size_t n = 0;
  while (auto m = ch.recv()) {
    std::cout << *m << ' ';
    n += m->size();
  }
  prod.join();
  std::cout << n << '\n';
  Cache c;
  std::vector<std::thread> ts;
  std::atomic<long> tot{0};
  for (int t = 0; t < 4; ++t)
    ts.emplace_back([&, t] {
      for (int i = 1; i <= 10; ++i)
        tot.fetch_add(c.get((i + t) % 10 + 1), std::memory_order_relaxed);
    });
  for (auto &t : ts)
    t.join();
  std::cout << tot << ' ' << c.size() << '\n';
  std::promise<int> pr;
  auto fut = pr.get_future().share();
  auto a = std::async(std::launch::async, [fut] { return fut.get() + 1; });
  auto b = std::async(std::launch::deferred, [fut] { return fut.get() * 2; });
  pr.set_value(20);
  std::cout << a.get() + b.get() << '\n';
  std::once_flag once;
  int calls = 0;
  for (int i = 0; i < 3; ++i)
    std::call_once(once, [&] { ++calls; });
  std::cout << calls
            << (fut.wait_for(std::chrono::seconds(0)) ==
                std::future_status::ready)
            << '\n';
  thread_local int tl = 5;
  std::thread([] { tl = 9; }).join();
  std::cout << tl << '\n';
}
