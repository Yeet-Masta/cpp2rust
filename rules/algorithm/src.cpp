// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <fstream>
#include <iterator>
#include <memory>
#include <string>
#include <type_traits>
#include <vector>

template <typename T1> void f1(T1 first, T1 last) {
  return std::sort(first, last);
}

// Values of different types are converted, compared and assigned by the
// functions of library.h, as C++ selects.
template <
    typename T1, typename T2,
    typename = typename std::enable_if<
        std::is_same<typename std::iterator_traits<T1>::value_type,
                     typename std::iterator_traits<T2>::value_type>::value &&
        !std::is_arithmetic<
            typename std::iterator_traits<T1>::reference>::value>::type>
T2 f2(T1 first, T1 last, T2 d_first) {
  return std::copy(first, last, d_first);
}

template <class T1, class T2,
          typename = typename std::enable_if<
              std::is_same<typename std::iterator_traits<T1>::value_type,
                           T2>::value &&
              !std::is_arithmetic<
                  typename std::iterator_traits<T1>::reference>::value>::type>
T1 f3(T1 first, T1 last, const T2 &value) {
  return std::find(first, last, value);
}

template <typename T1, typename T2> void f6(T1 first, T1 last, T2 comp) {
  return std::stable_sort(first, last, comp);
}

template <typename T1> T1 f8(T1 first, T1 last) {
  return std::max_element(first, last);
}

template <typename T1> void f9(T1 &a0, T1 &a1) { return std::swap(a0, a1); }

template <typename T1> T1 f10(T1 first, T1 last) {
  return std::unique(first, last);
}

template <class T1, class T2,
          typename = typename std::enable_if<std::is_same<
              typename std::iterator_traits<T1>::value_type, T2>::value>::type>
void f12(T1 first, T1 last, const T2 &value) {
  return std::fill(first, last, value);
}

template <typename T1> const T1 &f16(const T1 &a, const T1 &b) {
  return std::min(a, b);
}

template <typename T1> const T1 &f17(const T1 &a, const T1 &b) {
  return std::max(a, b);
}
