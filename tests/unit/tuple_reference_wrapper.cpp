// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References to objects that cannot be copied.
#include <cstdio>
#include <functional>
#include <thread>
struct NoCopy {
  int v = 3;
  NoCopy() = default;
  NoCopy(const NoCopy &) = delete;
  NoCopy(NoCopy &&) = default;
};
void show(NoCopy &n) { printf("%d\n", n.v); }
int main() {
  NoCopy n;
  std::thread w(show, std::ref(n));
  w.join();
  std::function<void()> g = std::bind(show, std::ref(n));
  g();
}
