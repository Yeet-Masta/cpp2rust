// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of std::pair that have no translation rule; see
// rules/string/library.h.
#include <compare>
#include <tuple>
#include <utility>

// [pairs.pair]: the constructors, for the members that are classes of the
// program or of the library. The converter constructs the
// arguments of pair_in_place in the pair that it returns.
template <class T1, class T2> std::pair<T1, T2> pair_in_place(T1, T2) {
  __builtin_unreachable();
}

template <class T1, class T2>
std::pair<T1, T2> pair_construct(const T1 &first, const T2 &second) {
  return pair_in_place<T1, T2>(T1(first), T2(second));
}
template <class T1, class T2, class U1, class U2>
std::pair<T1, T2> pair_construct(U1 &&first, U2 &&second) {
  return pair_in_place<T1, T2>(T1(std::forward<U1>(first)),
                               T2(std::forward<U2>(second)));
}
template <std::size_t... Is> struct pair_indexes {};
template <std::size_t N, std::size_t... Is>
struct pair_make_indexes : pair_make_indexes<N - 1, N - 1, Is...> {};
template <std::size_t... Is> struct pair_make_indexes<0, Is...> {
  typedef pair_indexes<Is...> type;
};
template <class T1, class T2, class... Args1, std::size_t... Is, class... Args2,
          std::size_t... Js>
std::pair<T1, T2> pair_piecewise(std::tuple<Args1...> &first,
                                 std::tuple<Args2...> &second,
                                 pair_indexes<Is...>, pair_indexes<Js...>) {
  return pair_in_place<T1, T2>(
      T1(std::forward<Args1>(std::get<Is>(first))...),
      T2(std::forward<Args2>(std::get<Js>(second))...));
}
template <class T1, class T2, class... Args1, class... Args2>
std::pair<T1, T2> pair_construct(std::piecewise_construct_t,
                                 std::tuple<Args1...> first,
                                 std::tuple<Args2...> second) {
  return pair_piecewise<T1, T2>(
      first, second, typename pair_make_indexes<sizeof...(Args1)>::type(),
      typename pair_make_indexes<sizeof...(Args2)>::type());
}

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
