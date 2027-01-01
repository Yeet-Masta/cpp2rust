// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of <utility> that have no translation rule; see
// rules/algorithm/library.h.
#include <utility>

template <class T, class U> T exchange(T &object, U &&value) {
  T old = std::move(object);
  object = std::forward<U>(value);
  return old;
}

// [utility.unreachable]
template <class = void> [[noreturn]] void unreachable() {
  __builtin_unreachable();
}
