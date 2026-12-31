// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [stream.types] and [fpos].
#ifndef _GLIBCXX_POSTYPES_H
#define _GLIBCXX_POSTYPES_H 1

#include <bits/c++config.h>
#include <cwchar>

// Not a system header, even if one includes it.
# 14 "bits/postypes.h"
namespace std {
typedef ptrdiff_t streamsize;
typedef long streamoff;

template <class State> class fpos {
public:
  fpos() : offset_(0), state_() {}
  fpos(streamoff offset) : offset_(offset), state_() {}
  operator streamoff() const { return offset_; }

  State state() const { return state_; }
  void state(State state) { state_ = state; }

  fpos &operator+=(streamoff offset) {
    offset_ += offset;
    return *this;
  }
  fpos &operator-=(streamoff offset) {
    offset_ -= offset;
    return *this;
  }
  fpos operator+(streamoff offset) const {
    fpos result(*this);
    result += offset;
    return result;
  }
  fpos operator-(streamoff offset) const {
    fpos result(*this);
    result -= offset;
    return result;
  }
  streamoff operator-(const fpos &other) const {
    return offset_ - other.offset_;
  }

private:
  streamoff offset_;
  State state_;
};

template <class State>
bool operator==(const fpos<State> &a, const fpos<State> &b) {
  return streamoff(a) == streamoff(b);
}
#if __cplusplus <= 201703L
template <class State>
bool operator!=(const fpos<State> &a, const fpos<State> &b) {
  return streamoff(a) != streamoff(b);
}
#endif

typedef fpos<mbstate_t> streampos;
typedef fpos<mbstate_t> wstreampos;
#ifdef _GLIBCXX_USE_CHAR8_T
typedef fpos<mbstate_t> u8streampos;
#endif
typedef fpos<mbstate_t> u16streampos;
typedef fpos<mbstate_t> u32streampos;
} // namespace std

#endif
