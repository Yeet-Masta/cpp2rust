// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [unord.hash]: std::hash of the scalar types. The header of libstdc++ that it
// replaces also declares helpers of its strings and containers. The values are
// those of libstdc++, on which the order of the unordered containers depends.
#ifndef _FUNCTIONAL_HASH_H
#define _FUNCTIONAL_HASH_H 1

#include <type_traits>

// Not a system header, even if one includes it.
# 15 "bits/functional_hash.h"
namespace std {
template <class Result, class Arg> struct __hash_base {
  typedef Result result_type;
  typedef Arg argument_type;
};

template <class T> struct hash;

template <class T, class = void> struct __poison_hash {
  static constexpr bool __enable_hash_call = false;
};
template <class T>
struct __poison_hash<T, __void_t<decltype(hash<T>()(declval<T>()))>> {
  static constexpr bool __enable_hash_call = true;
};

template <class T, bool = is_enum<T>::value> struct __hash_enum {
private:
  __hash_enum(__hash_enum &&);
  ~__hash_enum();
};
template <class T> struct __hash_enum<T, true> {
  size_t operator()(T value) const noexcept {
    return static_cast<size_t>(value);
  }
};

template <class T> struct hash : __hash_enum<T> {};

template <class T> struct hash<T *> {
  size_t operator()(T *p) const noexcept { return reinterpret_cast<size_t>(p); }
};

template <> struct hash<bool> {
  size_t operator()(bool value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<char> {
  size_t operator()(char value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<signed char> {
  size_t operator()(signed char value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<unsigned char> {
  size_t operator()(unsigned char value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<wchar_t> {
  size_t operator()(wchar_t value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<char16_t> {
  size_t operator()(char16_t value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<char32_t> {
  size_t operator()(char32_t value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<short> {
  size_t operator()(short value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<int> {
  size_t operator()(int value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<long> {
  size_t operator()(long value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<long long> {
  size_t operator()(long long value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<unsigned short> {
  size_t operator()(unsigned short value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<unsigned int> {
  size_t operator()(unsigned int value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<unsigned long> {
  size_t operator()(unsigned long value) const noexcept {
    return static_cast<size_t>(value);
  }
};
#ifdef __SIZEOF_INT128__
template <> struct hash<__int128> {
  size_t operator()(__int128 value) const noexcept {
    return static_cast<size_t>(value);
  }
};
template <> struct hash<unsigned __int128> {
  size_t operator()(unsigned __int128 value) const noexcept {
    return static_cast<size_t>(value);
  }
};
#endif
template <> struct hash<unsigned long long> {
  size_t operator()(unsigned long long value) const noexcept {
    return static_cast<size_t>(value);
  }
};
#ifdef _GLIBCXX_USE_CHAR8_T
template <> struct hash<char8_t> {
  size_t operator()(char8_t value) const noexcept {
    return static_cast<size_t>(value);
  }
};
#endif

inline size_t __cpp2rust_shift_mix(size_t value) {
  return value ^ (value >> 47);
}

// MurmurHash64A.
inline size_t __cpp2rust_hash_bytes(const unsigned char *bytes, size_t size,
                                    size_t seed) {
  const size_t mul = 0xc6a4a7935bd1e995UL;
  size_t hash = seed ^ (size * mul);
  size_t i = 0;
  for (; i + 8 <= size; i += 8) {
    size_t word = 0;
    for (size_t j = 8; j > 0; --j) {
      word = (word << 8) | bytes[i + j - 1];
    }
    hash ^= __cpp2rust_shift_mix(word * mul) * mul;
    hash *= mul;
  }
  if (i < size) {
    size_t word = 0;
    for (size_t j = size; j > i; --j) {
      word = (word << 8) | bytes[j - 1];
    }
    hash ^= word;
    hash *= mul;
  }
  hash = __cpp2rust_shift_mix(hash) * mul;
  return __cpp2rust_shift_mix(hash);
}

template <> struct hash<float> {
  size_t operator()(float value) const noexcept {
    return value != 0.0f ? __cpp2rust_hash_bytes(
                               reinterpret_cast<const unsigned char *>(&value),
                               sizeof(value), 0xc70f6907UL)
                         : 0;
  }
};
template <> struct hash<double> {
  size_t operator()(double value) const noexcept {
    return value != 0.0 ? __cpp2rust_hash_bytes(
                              reinterpret_cast<const unsigned char *>(&value),
                              sizeof(value), 0xc70f6907UL)
                        : 0;
  }
};
template <> struct hash<long double> {
  size_t operator()(long double value) const noexcept {
    return hash<double>()(static_cast<double>(value));
  }
};
#if __cplusplus >= 201703L
template <> struct hash<nullptr_t> {
  size_t operator()(nullptr_t) const noexcept { return 0; }
};
#endif

template <class Hash> struct __is_fast_hash : public std::true_type {};
template <>
struct __is_fast_hash<hash<long double>> : public std::false_type {};
} // namespace std

// What only the library headers use is a part of them.
# 207 "bits/functional_hash.h" 3
namespace std {
struct _Hash_impl {
  static size_t hash(const void *ptr, size_t size,
                     size_t seed = static_cast<size_t>(0xc70f6907UL)) {
    return __cpp2rust_hash_bytes(static_cast<const unsigned char *>(ptr), size,
                                 seed);
  }
  template <class T> static size_t hash(const T &value) {
    return hash(&value, sizeof(value));
  }
  template <class T> static size_t __hash_combine(const T &value, size_t seed) {
    return hash(&value, sizeof(value), seed);
  }
};

} // namespace std

#endif
