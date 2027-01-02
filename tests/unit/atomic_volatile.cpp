// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Operations of volatile atomics.
#include <atomic>
#include <cstdio>
struct P {
  short a, b;
};
volatile std::atomic<int> counter(1);
volatile std::atomic_flag flag = ATOMIC_FLAG_INIT;
struct S {
  volatile std::atomic<bool> stop{false};
  volatile int n = 0;
};
int main() {
  counter++;
  counter += 4;
  counter = 7;
  counter.fetch_add(2, std::memory_order_relaxed);
  int expected = 9;
  printf("%d %d\n", counter.compare_exchange_strong(expected, 20),
         counter.load());
  int v = counter;
  printf("%d %d\n", v, std::atomic_fetch_add(&counter, 1));
  printf("%d", flag.test_and_set());
  printf("%d\n", std::atomic_flag_test_and_set(&flag));
  S s;
  s.stop = true;
  s.stop.store(!s.stop);
  printf("%d\n", s.stop.load());
  volatile std::atomic<P> p(P{1, 2});
  P old = p.exchange(P{3, 4});
  printf("%d %d\n", old.a, p.load().b);
  volatile std::atomic<float> f(1.5f);
  f += 2;
  printf("%g\n", f.load());
  int x = 5, y = 6;
  volatile std::atomic<int *> q(&x);
  q = &y;
  printf("%d\n", *q.load());
  const std::atomic_ref<int> r(x);
  r.store(8);
  r += 1;
  r.wait(3);
  printf("%d\n", x);
  const int &cx = x;
  std::atomic<int> a;
  a = 4;
  printf("%d %d\n", a.load(), (int)a);
  std::atomic_flag t{true};
  printf("%d\n", t.test());
}
