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

// Like a pair or a tuple of other types.
#if __cplusplus >= 202302L
template <class T1, class T2, std::__eligible_pair_like<std::pair<T1, T2>> P>
std::pair<T1, T2> pair_construct(P &&other) {
  using std::get;
  return pair_in_place<T1, T2>(T1(get<0>(std::forward<P>(other))),
                               T2(get<1>(std::forward<P>(other))));
}
template <class T1, class T2, class U1, class U2>
std::pair<T1, T2> pair_construct(std::pair<U1, U2> &other) {
  return pair_in_place<T1, T2>(T1(other.first), T2(other.second));
}
template <class T1, class T2, class U1, class U2>
std::pair<T1, T2> pair_construct(const std::pair<U1, U2> &&other) {
  return pair_in_place<T1, T2>(T1(std::forward<const U1>(other.first)),
                               T2(std::forward<const U2>(other.second)));
}

template <class T1, class T2, std::__eligible_pair_like<std::pair<T1, T2>> P>
std::pair<T1, T2> &pair_operator_Equal(std::pair<T1, T2> &self, P &&other) {
  using std::get;
  self.first = get<0>(std::forward<P>(other));
  self.second = get<1>(std::forward<P>(other));
  return self;
}
// The assignments to the objects that the members refer to.
template <class T1, class T2, std::__eligible_pair_like<std::pair<T1, T2>> P>
const std::pair<T1, T2> &pair_operator_Equal(const std::pair<T1, T2> &self,
                                             P &&other) {
  using std::get;
  self.first = get<0>(std::forward<P>(other));
  self.second = get<1>(std::forward<P>(other));
  return self;
}
template <class T1, class T2, class U1, class U2>
const std::pair<T1, T2> &pair_operator_Equal(const std::pair<T1, T2> &self,
                                             const std::pair<U1, U2> &other) {
  self.first = other.first;
  self.second = other.second;
  return self;
}
template <class T1, class T2, class U1, class U2>
const std::pair<T1, T2> &pair_operator_Equal(const std::pair<T1, T2> &self,
                                             std::pair<U1, U2> &&other) {
  self.first = std::forward<U1>(other.first);
  self.second = std::forward<U2>(other.second);
  return self;
}
template <class T1, class T2>
void pair_swap(const std::pair<T1, T2> &self, const std::pair<T1, T2> &other) {
  using std::swap;
  swap(self.first, other.first);
  swap(self.second, other.second);
}
#endif

template <class T1, class T2>
void pair_swap(std::pair<T1, T2> &self, std::pair<T1, T2> &other) {
  using std::swap;
  swap(self.first, other.first);
  swap(self.second, other.second);
}
template <class T1, class T2, class U1, class U2>
bool pair_operator_EqualEqual(const std::pair<T1, T2> &a,
                              const std::pair<U1, U2> &b) {
  return a.first == b.first && a.second == b.second;
}
#if __cplusplus >= 202002L
template <class Result, class T, class U>
Result pair_compare(const T &a, const U &b) {
  if constexpr (std::three_way_comparable_with<T, U>) {
    return a <=> b;
  } else {
    return a < b   ? std::weak_ordering::less
           : b < a ? std::weak_ordering::greater
                   : std::weak_ordering::equivalent;
  }
}
template <class T1, class T2, class U1, class U2>
std::common_comparison_category_t<std::__detail::__synth3way_t<T1, U1>,
                                  std::__detail::__synth3way_t<T2, U2>>
pair_operator_Spaceship(const std::pair<T1, T2> &a,
                        const std::pair<U1, U2> &b) {
  typedef std::common_comparison_category_t<
      std::__detail::__synth3way_t<T1, U1>,
      std::__detail::__synth3way_t<T2, U2>>
      Result;
  Result order = pair_compare<Result>(a.first, b.first);
  return order != 0 ? order : pair_compare<Result>(a.second, b.second);
}
#endif
