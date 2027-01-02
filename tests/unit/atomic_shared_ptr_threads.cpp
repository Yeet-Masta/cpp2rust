// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Smart pointers that threads share.
#include <atomic>
#include <cstdio>
#include <memory>
#include <thread>
#include <vector>
struct A {
  static std::atomic<int> count;
  int value;
  explicit A(int v) : value(v) { ++count; }
  ~A() { --count; }
};
std::atomic<int> A::count{0};
int main() {
  {
    std::vector<std::shared_ptr<A>> strong;
    for (int i = 0; i < 20; i++)
      strong.push_back(std::make_shared<A>(i));
    std::vector<std::weak_ptr<A>> weak(strong.begin(), strong.end());
    std::vector<std::thread> threads;
    std::atomic<int> expired{0};
    for (int t = 0; t < 4; t++)
      threads.emplace_back([&, t] {
        for (int i = 0; i < 2000; i++) {
          std::weak_ptr<A> w = weak[(i + t) % 20];
          if (auto p = w.lock()) {
            auto q = p;
            std::weak_ptr<A> again(q);
          } else {
            ++expired;
          }
          if (t == 0 && i % 100 == 0)
            strong[i / 100].reset();
        }
      });
    for (auto &t : threads)
      t.join();
    printf("%d %d\n", A::count.load(), expired.load() > 0);
  }
  std::atomic<std::shared_ptr<A>> shared(std::make_shared<A>(0));
  {
    std::vector<std::thread> threads;
    for (int t = 0; t < 4; t++)
      threads.emplace_back([&] {
        for (int i = 0; i < 300; i++) {
          auto old = shared.load();
          while (!shared.compare_exchange_weak(
              old, std::make_shared<A>(old->value + 1))) {
          }
        }
      });
    for (auto &t : threads)
      t.join();
  }
  printf("%d %d\n", shared.load()->value, A::count.load());
  shared = nullptr;
  printf("%d\n", A::count.load());
}
