// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Condition variables that are destroyed once a thread is notified.
#include <condition_variable>
#include <cstdio>
#include <mutex>
#include <thread>
#include <vector>
std::condition_variable *cond;
std::mutex mx;
int started;
void run() {
  std::unique_lock<std::mutex> lock(mx);
  if (++started >= 4) {
    cond->notify_all();
    delete cond;
    cond = nullptr;
  } else {
    cond->wait(lock);
  }
}
int main() {
  for (int j = 0; j < 20; ++j) {
    started = 0;
    cond = new std::condition_variable;
    std::vector<std::thread> threads;
    for (int i = 0; i < 4; ++i)
      threads.emplace_back(run);
    for (auto &t : threads)
      t.join();
  }
  puts("done");
}
