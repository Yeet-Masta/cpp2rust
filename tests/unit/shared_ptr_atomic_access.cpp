// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Atomic access to shared_ptr and weak_ptr.
#include <atomic>
#include <cstdio>
#include <memory>
#include <stdexcept>

static void functions() {
  auto p = std::make_shared<int>(3);
  auto q = std::atomic_load(&p);
  std::atomic_store(&p, std::make_shared<int>(4));
  printf("%d %d\n", *q, *p);
  auto e = q;
  printf("%d\n", std::atomic_compare_exchange_strong(&p, &e, q));
  printf("%d\n", *e);
  e = p;
  printf("%d\n",
         std::atomic_compare_exchange_weak_explicit(
             &p, &e, q, std::memory_order_seq_cst, std::memory_order_seq_cst));
  printf("%d\n", *std::atomic_exchange(&p, std::make_shared<int>(9)));
  printf("%d %d\n", *p, std::atomic_is_lock_free(&p));
}

static void objects() {
  std::atomic<std::weak_ptr<int>> w;
  auto p = std::make_shared<int>(3);
  w.store(p);
  printf("%d\n", *w.load().lock());
  std::atomic<std::shared_ptr<int>> s(p);
  auto e = p;
  printf("%d %ld\n", s.compare_exchange_strong(e, nullptr), p.use_count());
}

int main() {
  functions();
  objects();
}
