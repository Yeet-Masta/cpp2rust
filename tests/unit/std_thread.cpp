// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <condition_variable>
#include <iostream>
#include <map>
#include <mutex>
#include <queue>
#include <shared_mutex>
#include <sstream>
#include <string>
#include <thread>
#include <vector>
template <class T> class Queue {
  std::queue<T> q;
  mutable std::mutex m;
  std::condition_variable c;
  bool closed = false;

public:
  void push(T t) {
    {
      std::lock_guard lock(m);
      q.push(std::move(t));
    }
    c.notify_one();
  }
  bool pop(T &t) {
    std::unique_lock<std::mutex> lock(m);
    c.wait(lock, [this] { return closed || !q.empty(); });
    if (q.empty())
      return false;
    t = std::move(q.front());
    q.pop();
    return true;
  }
  void close() {
    std::lock_guard<std::mutex> l(m);
    closed = true;
    c.notify_all();
  }
};
struct Logger {
  std::string name;
  explicit Logger(std::string n) : name(std::move(n)) {}
  ~Logger() { std::cout << "bye " << name << "\n"; }
};
static thread_local int counter = 10;
Logger &log() {
  static thread_local Logger l("tl");
  return l;
}
struct Bank {
  std::shared_mutex m;
  std::map<int, int> a;
  void add(int k, int v) {
    std::unique_lock l(m);
    a[k] += v;
  }
  int get(int k) {
    std::shared_lock l(m);
    return a[k];
  }
};
struct W {
  int n;
  void run(int k, int &out) { out = n * k; }
  void operator()() const {}
};
std::once_flag once;
int inits = 0;
struct Single {
  static Single &get() {
    static Single s;
    return s;
  }
  int v = 0;
  Single() {
    std::this_thread::sleep_for(std::chrono::milliseconds(2));
    ++inits;
  }
};
int main() {
  Queue<std::string> q;
  std::vector<std::string> got;
  std::thread t([&] {
    std::string s;
    while (q.pop(s))
      got.push_back(s);
  });
  for (int i = 0; i < 5; i++)
    q.push("item" + std::to_string(i));
  q.close();
  t.join();
  for (auto &s : got)
    std::cout << s << ' ';
  std::cout << '\n';
  Bank b;
  std::vector<std::thread> ts;
  for (int i = 0; i < 4; i++)
    ts.emplace_back([&b, i] {
      std::call_once(once, [] { ++inits; });
      Single::get();
      for (int k = 0; k < 50; k++)
        b.add(k % 5, i);
    });
  for (auto &x : ts)
    x.join();
  std::cout << b.get(3) << ' ' << inits << '\n';
  int out = 0;
  W w{7};
  std::thread u(&W::run, &w, 6, std::ref(out));
  std::cout << u.joinable();
  u.join();
  std::cout << out << u.joinable() << '\n';
  std::thread x([] {
    counter++;
    log();
    std::cout << counter << '\n';
  });
  x.join();
  std::cout << counter << '\n';
  std::mutex a, c;
  {
    std::scoped_lock l(a, c);
    std::cout << a.try_lock() << '\n';
  }
  std::unique_lock<std::mutex> ul(a, std::defer_lock), vl(c, std::defer_lock);
  std::lock(ul, vl);
  std::cout << ul.owns_lock() << vl.owns_lock() << '\n';
  ul.unlock();
  try {
    ul.unlock();
  } catch (const std::system_error &e) {
    std::cout << e.what() << ' '
              << (e.code() == std::errc::operation_not_permitted) << '\n';
  }
  std::condition_variable cv;
  std::cout << (cv.wait_for(vl, std::chrono::milliseconds(5)) ==
                std::cv_status::timeout)
            << cv.wait_for(vl, std::chrono::milliseconds(5),
                           [] { return false; })
            << '\n';
  std::thread::id none;
  std::cout << none << ' ' << (std::this_thread::get_id() != none) << '\n';
  std::recursive_mutex r;
  r.lock();
  std::cout << r.try_lock() << '\n';
  r.unlock();
  r.unlock();
  std::timed_mutex tm;
  std::cout << tm.try_lock_for(std::chrono::milliseconds(1)) << '\n';
  tm.unlock();
  try {
    std::thread().join();
  } catch (const std::system_error &e) {
    std::cout << e.code().value() << '\n';
  }
  std::cout << (std::thread::hardware_concurrency() > 0) << '\n';
  std::thread d([] {});
  d.detach();
}
