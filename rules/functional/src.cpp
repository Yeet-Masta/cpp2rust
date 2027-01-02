// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <functional>
#include <string>

template <typename T1> using t1 = std::reference_wrapper<T1>;

template <typename T1> using t2 = typename std::reference_wrapper<T1>::type;

template <typename T1> std::reference_wrapper<T1> f1(T1 &a0) {
  return std::reference_wrapper<T1>(a0);
}

template <typename T1> T1 &f2(const std::reference_wrapper<T1> &a0) {
  return a0.operator T1 &();
}

template <typename T1> T1 &f3(const std::reference_wrapper<T1> &a0) {
  return a0.get();
}

using t3 = std::hash<std::string>;

std::size_t f4(const std::hash<std::string> &a0, const std::string &a1) {
  return a0(a1);
}

template <typename T1> std::reference_wrapper<const T1> f5(const T1 &a0) {
  return std::reference_wrapper<const T1>(a0);
}

template <typename T1>
const T1 &f6(const std::reference_wrapper<const T1> &a0) {
  return a0.operator const T1 &();
}

template <typename T1>
const T1 &f7(const std::reference_wrapper<const T1> &a0) {
  return a0.get();
}
