// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <barrier>
#include <future>
#include <iostream>
#include <latch>
#include <numeric>
#include <semaphore>
#include <stop_token>
#include <thread>
#include <vector>
int fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
int main() {
  auto f = std::async(std::launch::async, fib, 10);
  auto g = std::async(
      std::launch::deferred,
      [](int a, std::string s) { return s + std::to_string(a); }, 4, "x");
  std::cout << f.get() << ' '
            << (g.wait_for(std::chrono::seconds(0)) ==
                std::future_status::deferred)
            << ' ' << g.get() << '\n';
  std::promise<int> p;
  auto pf = p.get_future();
  std::thread t([&p] { p.set_value(5); });
  std::cout << pf.get() << pf.valid() << '\n';
  t.join();
  auto e = std::async([]() -> int { throw std::runtime_error("oops"); });
  try {
    e.get();
  } catch (const std::exception &x) {
    std::cout << x.what() << '\n';
  }
  std::packaged_task<int(int, int)> task([](int a, int b) { return a * b; });
  auto tf = task.get_future();
  std::thread tt(std::move(task), 6, 7);
  tt.join();
  std::cout << tf.get() << '\n';
  std::future<int> broken;
  {
    std::promise<int> q;
    broken = q.get_future();
  }
  try {
    broken.get();
  } catch (const std::future_error &x) {
    std::cout << x.what() << ' '
              << (x.code() == std::future_errc::broken_promise) << '\n';
  }
  std::promise<void> v;
  std::shared_future<void> sf = v.get_future().share();
  std::latch done(3);
  std::atomic<int> n{0};
  std::vector<std::jthread> js;
  for (int i = 0; i < 3; i++)
    js.emplace_back([&, sf] {
      sf.wait();
      n += 1;
      done.count_down();
    });
  v.set_value();
  done.wait();
  std::cout << n << '\n';
  js.clear();
  int phases = 0;
  std::barrier b(3, [&]() noexcept { phases++; });
  {
    std::vector<std::jthread> k;
    for (int i = 0; i < 3; i++)
      k.emplace_back([&] {
        for (int j = 0; j < 4; j++)
          b.arrive_and_wait();
      });
  }
  std::cout << phases << '\n';
  std::counting_semaphore<4> s(2);
  s.acquire();
  std::cout << s.try_acquire() << s.try_acquire() << '\n';
  s.release(2);
  std::binary_semaphore bs{0};
  std::cout << bs.try_acquire_for(std::chrono::milliseconds(2)) << '\n';
  std::atomic<int> loops{0};
  {
    std::jthread j([&](std::stop_token st) {
      std::stop_callback cb(st, [] { std::cout << "stop\n"; });
      while (!st.stop_requested()) {
        loops++;
        std::this_thread::yield();
      }
    });
    while (loops < 3)
      std::this_thread::yield();
  }
  std::cout << (loops >= 3) << '\n';
  std::vector<int> data(1000);
  std::iota(data.begin(), data.end(), 1);
  std::vector<std::future<long>> fs;
  for (int i = 0; i < 4; i++)
    fs.push_back(std::async(std::launch::async, [&data, i] {
      return std::accumulate(data.begin() + i * 250,
                             data.begin() + (i + 1) * 250, 0L);
    }));
  long sum = 0;
  for (auto &x : fs)
    sum += x.get();
  std::cout << sum << '\n';
  int r = 3;
  std::promise<int &> rp;
  rp.set_value(r);
  rp.get_future().get() = 9;
  std::cout << r << '\n';
}
