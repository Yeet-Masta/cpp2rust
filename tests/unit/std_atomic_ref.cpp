// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <atomic>
#include <cstdio>
int main() {
  int x = 4;
  std::atomic_ref<int> r(x);
  r += 3;
  r.store(r.load() * 2);
  printf("%d\n", x);
  std::atomic<int> a;
  a.wait(1);
  a.notify_all();
  printf("%d\n", a.load());
  std::atomic_flag f;
  f.test_and_set();
  f.wait(false);
  printf("%d\n", f.test());
}
