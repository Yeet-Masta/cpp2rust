// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of <functional> that have no translation rule; see
// rules/algorithm/library.h.
#include <functional>

template <class T> std::reference_wrapper<T> ref(T &object) {
  return std::reference_wrapper<T>(object);
}
template <class T> std::reference_wrapper<const T> cref(const T &object) {
  return std::reference_wrapper<const T>(object);
}
