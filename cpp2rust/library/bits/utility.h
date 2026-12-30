// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [intseq].
#ifndef CPP2RUST_LIBRARY_BITS_UTILITY_H
#define CPP2RUST_LIBRARY_BITS_UTILITY_H

#define integer_sequence __system_integer_sequence
#define make_integer_sequence __system_make_integer_sequence
#define index_sequence __system_index_sequence
#define make_index_sequence __system_make_index_sequence
#define index_sequence_for __system_index_sequence_for
#include_next <bits/utility.h>
#undef integer_sequence
#undef make_integer_sequence
#undef index_sequence
#undef make_index_sequence
#undef index_sequence_for

#if __cplusplus >= 201402L
// Not a system header, even if one includes it.
# 24 "bits/utility.h"
namespace std {
template <class T, T... Is> struct integer_sequence {
  typedef T value_type;
  static constexpr size_t size() noexcept { return sizeof...(Is); }
};

template <class T, T N>
using make_integer_sequence = __make_integer_seq<integer_sequence, T, N>;

template <size_t... Is> using index_sequence = integer_sequence<size_t, Is...>;

template <size_t N>
using make_index_sequence = make_integer_sequence<size_t, N>;

template <class... Ts>
using index_sequence_for = make_index_sequence<sizeof...(Ts)>;
} // namespace std
#endif
#endif
