// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <chrono>
#include <cstdio>
#include <thread>
using namespace std::chrono_literals;
int main() {
  auto t0 = std::chrono::steady_clock::now();
  std::chrono::milliseconds ms = 2s + 5ms;
  printf("%ld\n", (long)ms.count());
  auto s = std::chrono::duration_cast<std::chrono::seconds>(ms);
  printf("%ld %d\n", (long)s.count(), ms > s);
  std::chrono::duration<double> f = ms;
  printf("%g\n", f.count());
  std::this_thread::sleep_for(1ms);
  auto dt = std::chrono::steady_clock::now() - t0;
  printf("%d\n",
         std::chrono::duration_cast<std::chrono::microseconds>(dt).count() >=
             1000);
  auto now = std::chrono::system_clock::now().time_since_epoch();
  printf("%d\n",
         std::chrono::duration_cast<std::chrono::hours>(now).count() > 400000);
  printf("%ld\n", (long)(1h / 1min));
}
