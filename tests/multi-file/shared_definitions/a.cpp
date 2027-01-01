// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Both files define the same types and functions, in different places.
#include <cstdio>

namespace lib {
enum class Mode { kFast, kSlow = 5 };
enum Error { kNone, kBad };
struct Parser {
  enum State { kStart, kEnd };
  State state = kStart;
  Mode next(Mode mode) {
    state = kEnd;
    return mode == Mode::kFast ? Mode::kSlow : Mode::kFast;
  }
};
inline const char *message(Error error) { return error == kBad ? "bad" : "ok"; }
inline int counter() {
  static int count = 0;
  return ++count;
}
template <class T> T twice(T value) { return value + value; }
} // namespace lib

static int local() { return 1; }

lib::Mode other(lib::Error error);

int main() {
  lib::Parser parser;
  std::printf("%d %d\n", static_cast<int>(parser.next(lib::Mode::kFast)),
              static_cast<int>(parser.state));
  std::printf("%s %d %d\n", lib::message(lib::kBad), lib::counter(),
              lib::twice(4));
  std::printf("%d\n", static_cast<int>(other(lib::kNone)));
  std::printf("%d %d\n", lib::counter(), local());
}
