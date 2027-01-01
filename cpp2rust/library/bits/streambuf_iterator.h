// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [istreambuf.iterator] and [ostreambuf.iterator].
#ifndef _STREAMBUF_ITERATOR_H
#define _STREAMBUF_ITERATOR_H 1

#include <bits/stl_iterator_base_types.h>
#include <iosfwd>
#include <streambuf>

// Not a system header, even if one includes it.
# 15 "bits/streambuf_iterator.h"
namespace std {
template <class CharT, class Traits> class istreambuf_iterator {
public:
  typedef input_iterator_tag iterator_category;
  typedef CharT value_type;
  typedef typename Traits::off_type difference_type;
#if __cplusplus >= 202002L
  typedef void pointer;
#else
  typedef CharT *pointer;
#endif
  typedef CharT reference;
  typedef CharT char_type;
  typedef Traits traits_type;
  typedef typename Traits::int_type int_type;
  typedef basic_streambuf<CharT, Traits> streambuf_type;
  typedef basic_istream<CharT, Traits> istream_type;

  class __proxy {
  public:
    __proxy(CharT value, streambuf_type *buffer) noexcept
        : value_(value), buffer_(buffer) {}
    CharT operator*() const noexcept { return value_; }
    streambuf_type *__buffer() const noexcept { return buffer_; }

  private:
    CharT value_;
    streambuf_type *buffer_;
  };

  istreambuf_iterator() noexcept : buffer_(nullptr) {}
#if __cplusplus >= 202002L
  istreambuf_iterator(default_sentinel_t) noexcept : buffer_(nullptr) {}
#endif
  istreambuf_iterator(istream_type &stream) noexcept
      : buffer_(stream.rdbuf()) {}
  istreambuf_iterator(streambuf_type *buffer) noexcept : buffer_(buffer) {}
  istreambuf_iterator(const __proxy &proxy) noexcept
      : buffer_(proxy.__buffer()) {}

  CharT operator*() const { return static_cast<CharT>(buffer_->sgetc()); }
  istreambuf_iterator &operator++() {
    buffer_->sbumpc();
    return *this;
  }
  __proxy operator++(int) {
    return __proxy(static_cast<CharT>(buffer_->sbumpc()), buffer_);
  }

  bool equal(const istreambuf_iterator &other) const {
    return __at_end() == other.__at_end();
  }
  bool __at_end() const {
    return buffer_ == nullptr ||
           buffer_->sgetc() == static_cast<typename Traits::int_type>(-1);
  }

private:
  streambuf_type *buffer_;
};

template <class CharT, class Traits>
bool operator==(const istreambuf_iterator<CharT, Traits> &a,
                const istreambuf_iterator<CharT, Traits> &b) {
  return a.equal(b);
}
#if __cplusplus >= 202002L
template <class CharT, class Traits>
bool operator==(const istreambuf_iterator<CharT, Traits> &a,
                default_sentinel_t) {
  return a.__at_end();
}
#else
template <class CharT, class Traits>
bool operator!=(const istreambuf_iterator<CharT, Traits> &a,
                const istreambuf_iterator<CharT, Traits> &b) {
  return !a.equal(b);
}
#endif

template <class CharT, class Traits> class ostreambuf_iterator {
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
  typedef basic_streambuf<CharT, Traits> streambuf_type;
  typedef basic_ostream<CharT, Traits> ostream_type;

#if __cplusplus >= 202002L
  ostreambuf_iterator() noexcept : buffer_(nullptr), failed_(false) {}
#endif
  ostreambuf_iterator(ostream_type &stream) noexcept
      : buffer_(stream.rdbuf()), failed_(buffer_ == nullptr) {}
  ostreambuf_iterator(streambuf_type *buffer) noexcept
      : buffer_(buffer), failed_(buffer_ == nullptr) {}

  ostreambuf_iterator &operator=(CharT value) {
    if (!failed_ &&
        buffer_->sputc(value) == static_cast<typename Traits::int_type>(-1)) {
      failed_ = true;
    }
    return *this;
  }
  ostreambuf_iterator &operator*() noexcept { return *this; }
  ostreambuf_iterator &operator++() noexcept { return *this; }
  ostreambuf_iterator &operator++(int) noexcept { return *this; }
  bool failed() const noexcept { return failed_; }
  // Called by the headers of libstdc++.
  ostreambuf_iterator &_M_put(const CharT *s, streamsize n) {
    if (!failed_ && buffer_->sputn(s, n) != n) {
      failed_ = true;
    }
    return *this;
  }

private:
  streambuf_type *buffer_;
  bool failed_;
};
} // namespace std

#endif
