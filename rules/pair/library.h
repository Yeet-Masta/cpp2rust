// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of std::pair that have no translation rule; see
// rules/string/library.h.
#include <compare>
#include <utility>

template <class T1, class T2>
void pair_swap(std::pair<T1, T2> &self, std::pair<T1, T2> &other) {
  std::swap(self.first, other.first);
  std::swap(self.second, other.second);
}
#if __cplusplus >= 202002L
template <class T1, class T2>
std::common_comparison_category_t<std::__detail::__synth3way_t<T1>,
                                  std::__detail::__synth3way_t<T2>>
pair_operator_Spaceship(const std::pair<T1, T2> &a,
                        const std::pair<T1, T2> &b) {
  if constexpr (std::three_way_comparable<T1>) {
    std::common_comparison_category_t<std::__detail::__synth3way_t<T1>,
                                      std::__detail::__synth3way_t<T2>>
        order = a.first <=> b.first;
    if (order != 0) {
      return order;
    }
  } else {
    if (a.first < b.first) {
      return std::weak_ordering::less;
    }
    if (b.first < a.first) {
      return std::weak_ordering::greater;
    }
  }
  if constexpr (std::three_way_comparable<T2>) {
    std::common_comparison_category_t<std::__detail::__synth3way_t<T1>,
                                      std::__detail::__synth3way_t<T2>>
        order = a.second <=> b.second;
    if (order != 0) {
      return order;
    }
  } else {
    if (a.second < b.second) {
      return std::weak_ordering::less;
    }
    if (b.second < a.second) {
      return std::weak_ordering::greater;
    }
  }
  return std::strong_ordering::equal;
}
#endif
