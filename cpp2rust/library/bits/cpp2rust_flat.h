// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// What <flat_map> and <flat_set> have in common.
#ifndef CPP2RUST_LIBRARY_BITS_CPP2RUST_FLAT_H
#define CPP2RUST_LIBRARY_BITS_CPP2RUST_FLAT_H

#include <algorithm>
#include <bits/cpp2rust_container.h>
#include <compare>
#include <concepts>
#include <functional>
#include <initializer_list>
#include <iterator>
#include <memory>
#include <ranges>
#include <stdexcept>
#include <vector>

// Not a system header, even if one includes it.
# 23 "bits/cpp2rust_flat.h"
namespace std {
struct sorted_unique_t {
  explicit sorted_unique_t() = default;
};
inline constexpr sorted_unique_t sorted_unique{};
struct sorted_equivalent_t {
  explicit sorted_equivalent_t() = default;
};
inline constexpr sorted_equivalent_t sorted_equivalent{};

// The tag for sorted elements.
template <bool Unique>
using __cpp2rust_sorted =
    conditional_t<Unique, sorted_unique_t, sorted_equivalent_t>;

template <class Compare>
concept __cpp2rust_transparent = requires { typename Compare::is_transparent; };

// The position of the first element that isn't less than the key, or with
// After, of the first one that the key is less than.
template <bool After, class Container, class Key, class Compare>
size_t __cpp2rust_flat_bound(const Container &keys, const Key &key,
                             const Compare &compare) {
  size_t first = 0;
  size_t count = keys.size();
  while (count > 0) {
    size_t half = count / 2;
    bool before;
    if constexpr (After) {
      before = !compare(key, keys[first + half]);
    } else {
      before = compare(keys[first + half], key);
    }
    if (before) {
      first += half + 1;
      count -= half + 1;
    } else {
      count = half;
    }
  }
  return first;
}

// The positions of the elements in the order of the keys, without those of
// equivalent keys after the first one if Unique.
template <bool Unique, class Container, class Compare>
vector<size_t> __cpp2rust_flat_order(const Container &keys,
                                     const Compare &compare) {
  vector<size_t> order;
  for (size_t i = 0; i < keys.size(); ++i) {
    order.push_back(i);
  }
  std::stable_sort(order.begin(), order.end(), [&](size_t a, size_t b) {
    return static_cast<bool>(compare(keys[a], keys[b]));
  });
  if constexpr (Unique) {
    size_t kept = 0;
    for (size_t i = 0; i < order.size(); ++i) {
      if (kept == 0 || compare(keys[order[kept - 1]], keys[order[i]])) {
        order[kept] = order[i];
        ++kept;
      }
    }
    order.resize(kept);
  }
  return order;
}

template <class Container>
void __cpp2rust_flat_permute(Container &values, const vector<size_t> &order) {
  bool changes = order.size() != values.size();
  for (size_t i = 0; !changes && i < order.size(); ++i) {
    changes = order[i] != i;
  }
  if (!changes) {
    return;
  }
  vector<typename Container::value_type> sorted;
  sorted.reserve(order.size());
  for (size_t i : order) {
    sorted.push_back(std::move(values[i]));
  }
  values.clear();
  for (auto &value : sorted) {
    values.insert(values.end(), std::move(value));
  }
}
} // namespace std

#endif
