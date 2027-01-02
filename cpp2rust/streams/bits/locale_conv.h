// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [depr.conversions].
#ifndef _LOCALE_CONV_H
#define _LOCALE_CONV_H 1

#include <bits/codecvt.h>
#include <bits/unique_ptr.h>
#include <stdexcept>
#include <streambuf>
#include <string>

// Not a system header, even if one includes it.
# 17 "bits/locale_conv.h"
namespace std {
_GLIBCXX_BEGIN_NAMESPACE_CXX11
template <class Codecvt, class Elem = wchar_t,
          class WideAlloc = allocator<Elem>, class ByteAlloc = allocator<char>>
class wstring_convert {
public:
  typedef basic_string<char, char_traits<char>, ByteAlloc> byte_string;
  typedef basic_string<Elem, char_traits<Elem>, WideAlloc> wide_string;
  typedef typename Codecvt::state_type state_type;
  typedef typename wide_string::traits_type::int_type int_type;

  wstring_convert() : wstring_convert(new Codecvt()) {}
  explicit wstring_convert(Codecvt *codecvt)
      : codecvt_(codecvt), state_(), converted_(0), has_errors_(false),
        keeps_state_(false) {}
  wstring_convert(Codecvt *codecvt, state_type state)
      : codecvt_(codecvt), state_(state), converted_(0), has_errors_(false),
        keeps_state_(true) {}
  explicit wstring_convert(const byte_string &byte_error,
                           const wide_string &wide_error = wide_string())
      : codecvt_(new Codecvt()), byte_error_(byte_error),
        wide_error_(wide_error), state_(), converted_(0), has_errors_(true),
        keeps_state_(false) {}
  wstring_convert(const wstring_convert &) = delete;
  wstring_convert &operator=(const wstring_convert &) = delete;

  wide_string from_bytes(char byte) { return from_bytes(&byte, &byte + 1); }
  wide_string from_bytes(const char *text) {
    return from_bytes(text, text + char_traits<char>::length(text));
  }
  wide_string from_bytes(const byte_string &text) {
    return from_bytes(text.data(), text.data() + text.size());
  }
  wide_string from_bytes(const char *begin, const char *end) {
    wide_string result;
    if (!keeps_state_) {
      state_ = state_type();
    }
    converted_ = 0;
    const char *next = begin;
    while (next != end) {
      Elem units[64];
      Elem *units_end = &units[0];
      const char *from = next;
      codecvt_base::result status = codecvt_->in(
          state_, from, end, next, &units[0], &units[0] + 64, units_end);
      if (status == codecvt_base::noconv) {
        for (next = from; next != end; ++next) {
          result.push_back(static_cast<Elem>(*next));
        }
        break;
      }
      result.append(&units[0], static_cast<size_t>(units_end - &units[0]));
      // An incomplete character is left out.
      if (status == codecvt_base::partial && next == from &&
          units_end == &units[0]) {
        break;
      }
      if (status == codecvt_base::error ||
          (next == from && units_end == &units[0])) {
        converted_ = static_cast<size_t>(next - begin);
        if (has_errors_) {
          return wide_error_;
        }
        throw range_error("wstring_convert::from_bytes");
      }
    }
    converted_ = static_cast<size_t>(next - begin);
    return result;
  }

  byte_string to_bytes(Elem c) { return to_bytes(&c, &c + 1); }
  byte_string to_bytes(const Elem *text) {
    return to_bytes(text, text + char_traits<Elem>::length(text));
  }
  byte_string to_bytes(const wide_string &text) {
    return to_bytes(text.data(), text.data() + text.size());
  }
  byte_string to_bytes(const Elem *begin, const Elem *end) {
    byte_string result;
    if (!keeps_state_) {
      state_ = state_type();
    }
    converted_ = 0;
    const Elem *next = begin;
    while (next != end) {
      char bytes[64];
      char *bytes_end = &bytes[0];
      const Elem *from = next;
      codecvt_base::result status = codecvt_->out(
          state_, from, end, next, &bytes[0], &bytes[0] + 64, bytes_end);
      if (status == codecvt_base::noconv) {
        for (next = from; next != end; ++next) {
          result.push_back(static_cast<char>(*next));
        }
        break;
      }
      result.append(&bytes[0], static_cast<size_t>(bytes_end - &bytes[0]));
      if (status == codecvt_base::partial && next == from &&
          bytes_end == &bytes[0]) {
        break;
      }
      if (status == codecvt_base::error ||
          (next == from && bytes_end == &bytes[0])) {
        converted_ = static_cast<size_t>(next - begin);
        if (has_errors_) {
          return byte_error_;
        }
        throw range_error("wstring_convert::to_bytes");
      }
    }
    converted_ = static_cast<size_t>(next - begin);
    return result;
  }

  size_t converted() const noexcept { return converted_; }
  state_type state() const { return state_; }

private:
  unique_ptr<Codecvt> codecvt_;
  byte_string byte_error_;
  wide_string wide_error_;
  state_type state_;
  size_t converted_;
  bool has_errors_;
  bool keeps_state_;
};
_GLIBCXX_END_NAMESPACE_CXX11

template <class Codecvt, class Elem = wchar_t, class Traits = char_traits<Elem>>
class wbuffer_convert : public basic_streambuf<Elem, Traits> {
public:
  typedef typename Codecvt::state_type state_type;
  typedef typename Traits::int_type int_type;

  wbuffer_convert() : wbuffer_convert(nullptr) {}
  explicit wbuffer_convert(streambuf *buffer, Codecvt *codecvt = new Codecvt(),
                           state_type state = state_type())
      : buffer_(buffer), codecvt_(codecvt), state_(state), size_(0) {
    if (buffer_ != nullptr) {
      this->setp(&out_[0], &out_[0] + __size);
    }
  }
  ~wbuffer_convert() override {}
  wbuffer_convert(const wbuffer_convert &) = delete;
  wbuffer_convert &operator=(const wbuffer_convert &) = delete;

  streambuf *rdbuf() const noexcept { return buffer_; }
  streambuf *rdbuf(streambuf *buffer) noexcept {
    streambuf *old = buffer_;
    buffer_ = buffer;
    this->setp(&out_[0], &out_[0] + __size);
    return old;
  }
  state_type state() const noexcept { return state_; }

protected:
  int sync() override {
    return buffer_ != nullptr && __write() && buffer_->pubsync() == 0 ? 0 : -1;
  }
  int_type overflow(int_type c) override {
    if (buffer_ == nullptr || !__write()) {
      return Traits::eof();
    }
    if (!Traits::eq_int_type(c, Traits::eof())) {
      return this->sputc(Traits::to_char_type(c));
    }
    return Traits::not_eof(c);
  }
  int_type underflow() override {
    if (buffer_ == nullptr) {
      return Traits::eof();
    }
    if (this->gptr() != this->egptr()) {
      return Traits::to_int_type(*this->gptr());
    }
    while (true) {
      int c = buffer_->sbumpc();
      if (c == EOF) {
        return Traits::eof();
      }
      bytes_[size_] = static_cast<char>(c);
      ++size_;
      const char *next = nullptr;
      Elem *end = nullptr;
      codecvt_base::result result =
          codecvt_->in(state_, &bytes_[0], &bytes_[0] + size_, next, &in_[0],
                       &in_[0] + 2, end);
      if (result == codecvt_base::noconv) {
        in_[0] = static_cast<Elem>(bytes_[0]);
        next = &bytes_[0] + 1;
        end = &in_[0] + 1;
      }
      size_t used = static_cast<size_t>(next - &bytes_[0]);
      for (size_t i = used; i < size_; ++i) {
        bytes_[i - used] = bytes_[i];
      }
      size_ -= used;
      if (end != &in_[0]) {
        this->setg(&in_[0], &in_[0], end);
        return Traits::to_int_type(*this->gptr());
      }
      if (result == codecvt_base::error || size_ == sizeof(bytes_)) {
        return Traits::eof();
      }
    }
  }

private:
  static constexpr size_t __size = 64;

  bool __write() {
    const Elem *next = this->pbase();
    const Elem *end = this->pptr();
    while (next != end) {
      char bytes[64];
      char *bytes_end = &bytes[0];
      const Elem *from = next;
      codecvt_base::result result = codecvt_->out(
          state_, from, end, next, &bytes[0], &bytes[0] + 64, bytes_end);
      if (result == codecvt_base::noconv) {
        bytes[0] = static_cast<char>(*from);
        bytes_end = &bytes[0] + 1;
        next = from + 1;
      }
      streamsize n = bytes_end - &bytes[0];
      if (buffer_->sputn(&bytes[0], n) != n || result == codecvt_base::error ||
          (next == from && n == 0)) {
        return false;
      }
    }
    this->setp(&out_[0], &out_[0] + __size);
    return true;
  }

  streambuf *buffer_;
  unique_ptr<Codecvt> codecvt_;
  state_type state_;
  Elem out_[__size];
  Elem in_[2];
  char bytes_[8];
  size_t size_;
};
} // namespace std

#endif
