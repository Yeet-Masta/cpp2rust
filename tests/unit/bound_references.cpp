// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions, futures and wrappers that hold references.
#include <cstdio>
#include <functional>
#include <future>
#include <tuple>
int main() {
  std::promise<void> pr;
  std::future<void> f = pr.get_future();
  std::tuple<std::reference_wrapper<std::future<void>>> t(f);
  pr.set_value();
  std::get<0>(t).get().wait();
  puts("ok");
}
