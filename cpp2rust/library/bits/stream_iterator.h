// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [stream.iterators].
#ifndef _STREAM_ITERATOR_H
#define _STREAM_ITERATOR_H 1

#include <bits/stl_iterator.h>
#include <iosfwd>

// Not a system header, even if one includes it.
# 14 "bits/stream_iterator.h"
namespace std {
template <class T, class CharT = char, class Traits = char_traits<CharT>,
          class Distance = ptrdiff_t>
class istream_iterator {
public:
  typedef input_iterator_tag iterator_category;
  typedef T value_type;
  typedef Distance difference_type;
  typedef const T *pointer;
  typedef const T &reference;
  typedef CharT char_type;
  typedef Traits traits_type;
  typedef basic_istream<CharT, Traits> istream_type;

  istream_iterator() : stream_(nullptr), value_() {}
#if __cplusplus >= 202002L
  istream_iterator(default_sentinel_t) : stream_(nullptr), value_() {}
#endif
  istream_iterator(istream_type &stream) : stream_(&stream), value_() {
    __read();
  }

  const T &operator*() const noexcept { return value_; }
  const T *operator->() const noexcept { return &value_; }
  istream_iterator &operator++() {
    __read();
    return *this;
  }
  istream_iterator operator++(int) {
    istream_iterator old = *this;
    __read();
    return old;
  }

  bool __equal(const istream_iterator &other) const noexcept {
    return stream_ == other.stream_;
  }
  bool __at_end() const noexcept { return stream_ == nullptr; }

private:
  void __read() {
    if (stream_ != nullptr && !(*stream_ >> value_)) {
      stream_ = nullptr;
    }
  }

  // Null at the end of the stream.
  istream_type *stream_;
  T value_;
};

template <class T, class CharT, class Traits, class Distance>
bool operator==(
    const istream_iterator<T, CharT, Traits, Distance> &a,
    const istream_iterator<T, CharT, Traits, Distance> &b) noexcept {
  return a.__equal(b);
}
#if __cplusplus < 202002L
template <class T, class CharT, class Traits, class Distance>
bool operator!=(
    const istream_iterator<T, CharT, Traits, Distance> &a,
    const istream_iterator<T, CharT, Traits, Distance> &b) noexcept {
  return !a.__equal(b);
}
#else
template <class T, class CharT, class Traits, class Distance>
bool operator==(const istream_iterator<T, CharT, Traits, Distance> &it,
                default_sentinel_t) noexcept {
  return it.__at_end();
}
#endif

template <class T, class CharT = char, class Traits = char_traits<CharT>>
class ostream_iterator {
public:
  typedef output_iterator_tag iterator_category;
  typedef void value_type;
#if __cplusplus >= 202002L
  typedef ptrdiff_t difference_type;
#else
  typedef void difference_type;
#endif
  typedef void pointer;
  typedef void reference;
  typedef CharT char_type;
  typedef Traits traits_type;
  typedef basic_ostream<CharT, Traits> ostream_type;

  ostream_iterator(ostream_type &stream) noexcept
      : stream_(&stream), delimiter_(nullptr) {}
  ostream_iterator(ostream_type &stream, const CharT *delimiter) noexcept
      : stream_(&stream), delimiter_(delimiter) {}

  ostream_iterator &operator=(const T &value) {
    *stream_ << value;
    if (delimiter_ != nullptr) {
      *stream_ << delimiter_;
    }
    return *this;
  }
  ostream_iterator &operator*() noexcept { return *this; }
  ostream_iterator &operator++() noexcept { return *this; }
  ostream_iterator &operator++(int) noexcept { return *this; }

private:
  ostream_type *stream_;
  const CharT *delimiter_;
};
} // namespace std

#endif
