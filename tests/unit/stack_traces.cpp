// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <stacktrace>
#include <string>
std::string where() {
  std::string text = std::to_string(std::stacktrace::current());
  return text.empty() || text.size() > 1 ? "ok" : "?";
}
int main() {
  std::stacktrace trace, now = std::stacktrace::current(0, 5);
  std::cout << trace.empty() << (now.size() <= 5)
            << (trace == std::stacktrace()) << where() << '\n';
  for (const std::stacktrace_entry &entry : trace)
    std::cout << entry << '\n';
  try {
    trace.at(3);
  } catch (const std::out_of_range &) {
    std::cout << "out\n";
  }
  std::stacktrace_entry none;
  std::cout << static_cast<bool>(none) << none.source_line() << '\n';
  std::cout << (std::hash<std::stacktrace>()(trace) ==
                std::hash<std::stacktrace>()(std::stacktrace()))
            << '\n';
}
