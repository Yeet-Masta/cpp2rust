// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <atomic>
#include <cstdio>
#include <memory>
struct alignas(8) P {
  int x, y;
  P(int a, int b) : x(a), y(b) {}
};
enum class E { A, B };
std::atomic<int> g{1};
std::atomic_bool flag;
std::atomic_flag fl = ATOMIC_FLAG_INIT;
std::atomic<unsigned long> ul{5};
struct S {
  std::atomic<int> refs{1};
  mutable std::atomic<bool> dirty{false};
  std::atomic<S *> next{nullptr};
  void touch() const { dirty = true; }
};
int main() {
  g.fetch_add(2);
  g += 3;
  int e = 6;
  bool ok = g.compare_exchange_strong(e, 9);
  printf("%d %d\n", g.load(), ok);
  ok = g.compare_exchange_weak(e, 1, std::memory_order_acq_rel,
                               std::memory_order_relaxed);
  printf("%d %d %d\n", ok, e, (int)g);
  printf("%d %d %d %d ", g++, ++g, g--, --g);
  printf("%d %d %d\n", g.exchange(12), g.fetch_or(3), g.fetch_xor(1));
  g &= 6;
  g = 5;
  int k = g = 7;
  printf("%d %d\n", k, g.load(std::memory_order_acquire));
  printf("%d%d ", fl.test_and_set(), fl.test_and_set());
  fl.clear();
  printf("%d\n", fl.test_and_set());
  flag.store(true, std::memory_order_release);
  if (flag)
    printf("flag %d\n", !flag);
  S s, t{};
  s.next = &t;
  s.touch();
  printf("%d %d %d\n", s.dirty.load(), s.next.load() == &t,
         s.next.load()->refs.fetch_sub(1));
  std::atomic<double> d(1.5);
  d += 2;
  double de = 3.5;
  printf("%g %d\n", d.fetch_sub(1), d.compare_exchange_strong(de, 0));
  printf("%g\n", de);
  int arr[3] = {1, 2, 3};
  std::atomic<int *> p(arr);
  p++;
  ++p;
  printf("%d %d\n", *p.load(), *p.fetch_sub(2));
  printf("%d\n", *p);
  std::atomic<P> a(P(1, 2));
  P q(1, 2);
  printf("%d ", a.compare_exchange_strong(q, P(3, 4)));
  P r = a.load();
  printf("%d %d ", r.x, r.y);
  a.store(P(5, 6));
  r = a.exchange(q);
  printf("%d %d\n", r.x, a.load().y);
  std::atomic<E> en(E::A);
  en = E::B;
  printf("%d\n", en == E::B);
  std::atomic_store(&ul, 8ul);
  std::atomic_fetch_add(&ul, 1);
  printf("%lu %d\n", std::atomic_load(&ul), ul.is_lock_free());
  std::atomic_thread_fence(std::memory_order_seq_cst);
  auto sp = std::make_shared<std::atomic<int>>(3);
  (*sp)--;
  printf("%d\n", sp->load());
  static_assert(std::atomic<int>::is_always_lock_free);
  static std::atomic<int> cnt;
  printf("%d\n", ++cnt);
}
