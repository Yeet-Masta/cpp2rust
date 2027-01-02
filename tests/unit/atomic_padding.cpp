// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Atomic objects of structs with padding.
#include <atomic>
#include <chrono>
#include <cstdio>
#include <future>
#include <iostream>
#include <sstream>
#include <thread>
#include <vector>
struct alignas(4) S {
  char c;
  short s;
  bool operator==(const S &) const = default;
};
template <class T>
concept insertable = requires(std::ostream &o, const T &t) { o << t; };
int main() {
  using namespace std::chrono;
  printf("%d%d%d\n", insertable<sys_time<duration<float>>>,
         insertable<sys_days>, insertable<sys_seconds>);
  std::atomic<S> a(S{'a', 1});
  S old = a.load();
  while (!a.compare_exchange_weak(old, S{char(old.c + 1), short(old.s + 1)})) {
  }
  printf("%c %d\n", a.load().c, a.load().s);
  S wrong{'z', 1};
  printf("%d", a.compare_exchange_strong(wrong, S{}));
  printf(" %c\n", wrong.c);
  std::atomic<S> top(S{'t', 0});
  std::vector<std::thread> threads;
  for (int i = 0; i < 4; i++)
    threads.emplace_back([&] {
      for (int j = 0; j < 100; j++) {
        S p = top.load();
        while (!top.compare_exchange_weak(p, S{p.c, short(p.s + 1)})) {
        }
      }
    });
  for (auto &t : threads)
    t.join();
  printf("%d\n", top.load().s);
  S object{'q', 5};
  std::atomic_ref<S> ref(object);
  S expected = object;
  printf("%d %d\n", ref.compare_exchange_strong(expected, S{'r', 6}), object.s);
  std::promise<int> p;
  auto f = p.get_future();
  printf("%d\n", f.wait_for(seconds(0)) == std::future_status::timeout);
  std::thread setter([&] { p.set_value(3); });
  while (f.wait_for(seconds(0)) != std::future_status::ready) {
  }
  printf("%d\n", f.get());
  setter.join();
}
