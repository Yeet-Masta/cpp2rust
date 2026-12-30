// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <type_traits>

template <typename Ref, typename T1 = typename std::remove_reference<Ref>::type>
using t1 = typename std::remove_reference<Ref>::type;

template <typename T1> using t2 = typename std::enable_if<true, T1>::type;

template <typename T1> using t3 = typename std::add_lvalue_reference<T1>::type;

typedef std::integral_constant<bool, true> t4;

typedef std::integral_constant<bool, false> t5;

template <std::size_t T1> using t6 = std::integral_constant<std::size_t, T1>;

template <int T1> using t7 = std::integral_constant<int, T1>;
