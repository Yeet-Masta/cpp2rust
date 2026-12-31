// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <atomic>
#include <csignal>
#include <cstdio>
namespace {
volatile std::sig_atomic_t status;
std::atomic<int> hits{0};
} // namespace
extern "C" void handler(int s) {
  status = s;
  ++hits;
}
int main() {
  auto old = std::signal(SIGINT, handler);
  std::printf("%d\n", old == SIG_DFL);
  std::raise(SIGINT);
  std::printf("%d %d\n", status == SIGINT, hits.load());
  std::signal(SIGINT, [](int s) { status = -s; });
  std::raise(SIGINT);
  std::printf("%d %d\n", status == -SIGINT, hits.load());
  std::signal(SIGINT, SIG_IGN);
  std::raise(SIGINT);
  std::printf("%d\n", hits.load());
}
