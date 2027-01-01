// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>

static int local() { return 2; }

namespace lib {
enum Error { kNone, kBad };

template <class T> T twice(T value) { return value + value; }

inline int counter() {
  static int count = 0;
  return ++count;
}

inline const char *message(Error error) { return error == kBad ? "bad" : "ok"; }

enum class Mode { kFast, kSlow = 5 };

struct Parser {
  enum State { kStart, kEnd };
  State state = kStart;
  Mode next(Mode mode) {
    state = kEnd;
    return mode == Mode::kFast ? Mode::kSlow : Mode::kFast;
  }
};
} // namespace lib

lib::Mode other(lib::Error error) {
  lib::Parser parser;
  std::printf("%s %d %d %d %d\n", lib::message(error), lib::counter(), local(),
              lib::twice(5), static_cast<int>(parser.state));
  return parser.next(lib::Mode::kFast);
}
