// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [ios].
#ifndef _BASIC_IOS_H
#define _BASIC_IOS_H 1

#include <bits/ios_base.h>
#include <bits/locale_facets.h>
#include <streambuf>

// Not a system header, even if one includes it.
# 15 "bits/basic_ios.h"
namespace std {
template <class CharT, class Traits> class basic_ios : public ios_base {
public:
  typedef CharT char_type;
  typedef Traits traits_type;
  typedef typename Traits::int_type int_type;
  typedef typename Traits::pos_type pos_type;
  typedef typename Traits::off_type off_type;
  typedef num_put<CharT, ostreambuf_iterator<CharT, Traits>> __num_put_type;
  typedef num_get<CharT, istreambuf_iterator<CharT, Traits>> __num_get_type;

  explicit basic_ios(basic_streambuf<CharT, Traits> *buffer)
      : buffer_(nullptr), tie_(nullptr), fill_(), has_fill_(false) {
    init(buffer);
  }
  ~basic_ios() override {}

  explicit operator bool() const { return !fail(); }
  bool operator!() const { return fail(); }

  iostate rdstate() const { return state_; }
  void clear(iostate state = goodbit) {
    state_ = buffer_ != nullptr ? state : state | badbit;
    if ((exceptions_ & state_) != goodbit) {
      throw failure("basic_ios::clear");
    }
  }
  void setstate(iostate state) { clear(state_ | state); }
  bool good() const { return state_ == goodbit; }
  bool eof() const { return (state_ & eofbit) != goodbit; }
  bool fail() const { return (state_ & (badbit | failbit)) != goodbit; }
  bool bad() const { return (state_ & badbit) != goodbit; }

  iostate exceptions() const { return exceptions_; }
  void exceptions(iostate except) {
    exceptions_ = except;
    clear(state_);
  }

  basic_ostream<CharT, Traits> *tie() const { return tie_; }
  basic_ostream<CharT, Traits> *tie(basic_ostream<CharT, Traits> *stream) {
    basic_ostream<CharT, Traits> *old = tie_;
    tie_ = stream;
    return old;
  }

  basic_streambuf<CharT, Traits> *rdbuf() const { return buffer_; }
  basic_streambuf<CharT, Traits> *
  rdbuf(basic_streambuf<CharT, Traits> *buffer) {
    basic_streambuf<CharT, Traits> *old = buffer_;
    buffer_ = buffer;
    clear();
    return old;
  }

  basic_ios &copyfmt(const basic_ios &other) {
    if (this != &other) {
      __notify(erase_event);
      __copy_format(other);
      tie_ = other.tie_;
      fill_ = other.fill();
      has_fill_ = true;
      __notify(copyfmt_event);
      exceptions(other.exceptions());
    }
    return *this;
  }

  CharT fill() const { return has_fill_ ? fill_ : widen(' '); }
  CharT fill(CharT c) {
    CharT old = fill();
    fill_ = c;
    has_fill_ = true;
    return old;
  }

  locale imbue(const locale &loc) {
    locale old = getloc();
    ios_base::imbue(loc);
    if (buffer_ != nullptr) {
      buffer_->pubimbue(loc);
    }
    return old;
  }

  char narrow(CharT c, char other) const {
    return use_facet<ctype<CharT>>(locale_).narrow(c, other);
  }
  CharT widen(char c) const {
    return use_facet<ctype<CharT>>(locale_).widen(c);
  }

  // Of an exception that a facet or the buffer throws.
  void __set_bad() {
    state_ |= badbit;
    if ((exceptions_ & badbit) != goodbit) {
      throw;
    }
  }
  // The buffer throws if the exceptions say so.
  void __set_state(iostate state) { state_ |= state; }

protected:
  basic_ios() : buffer_(nullptr), tie_(nullptr), fill_(), has_fill_(false) {}

  void init(basic_streambuf<CharT, Traits> *buffer) {
    flags_ = skipws | dec;
    precision_ = 6;
    width_ = 0;
    exceptions_ = goodbit;
    tie_ = nullptr;
    has_fill_ = false;
    buffer_ = buffer;
    state_ = buffer != nullptr ? goodbit : badbit;
  }
  void move(basic_ios &other) {
    __swap_format(other);
    tie_ = other.tie_;
    other.tie_ = nullptr;
    fill_ = other.fill_;
    has_fill_ = other.has_fill_;
    buffer_ = nullptr;
  }
  void move(basic_ios &&other) { move(other); }
  void swap(basic_ios &other) noexcept {
    __swap_format(other);
    std::swap(tie_, other.tie_);
    std::swap(fill_, other.fill_);
    std::swap(has_fill_, other.has_fill_);
  }
  void set_rdbuf(basic_streambuf<CharT, Traits> *buffer) { buffer_ = buffer; }

private:
  basic_streambuf<CharT, Traits> *buffer_;
  basic_ostream<CharT, Traits> *tie_;
  CharT fill_;
  bool has_fill_;
};
} // namespace std

#endif
