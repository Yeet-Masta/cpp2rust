// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [ios.base].
#ifndef _IOS_BASE_H
#define _IOS_BASE_H 1

#include <bits/locale_classes.h>
#include <bits/localefwd.h>
#include <iosfwd>
#include <stdexcept>
#include <system_error>

// Not a system header, even if one includes it.
# 17 "bits/ios_base.h"
namespace std {
#define __CPP2RUST_BITMASK(Type)                                               \
  constexpr Type operator&(Type a, Type b) { return Type(int(a) & int(b)); }   \
  constexpr Type operator|(Type a, Type b) { return Type(int(a) | int(b)); }   \
  constexpr Type operator^(Type a, Type b) { return Type(int(a) ^ int(b)); }   \
  constexpr Type operator~(Type a) { return Type(~int(a)); }                   \
  inline const Type &operator|=(Type &a, Type b) { return a = a | b; }         \
  inline const Type &operator&=(Type &a, Type b) { return a = a & b; }         \
  inline const Type &operator^=(Type &a, Type b) { return a = a ^ b; }

enum _Ios_Fmtflags : int {
  _S_boolalpha = 1,
  _S_dec = 1 << 1,
  _S_fixed = 1 << 2,
  _S_hex = 1 << 3,
  _S_internal = 1 << 4,
  _S_left = 1 << 5,
  _S_oct = 1 << 6,
  _S_right = 1 << 7,
  _S_scientific = 1 << 8,
  _S_showbase = 1 << 9,
  _S_showpoint = 1 << 10,
  _S_showpos = 1 << 11,
  _S_skipws = 1 << 12,
  _S_unitbuf = 1 << 13,
  _S_uppercase = 1 << 14
};
__CPP2RUST_BITMASK(_Ios_Fmtflags)

enum _Ios_Openmode : int {
  _S_app = 1,
  _S_ate = 1 << 1,
  _S_bin = 1 << 2,
  _S_in = 1 << 3,
  _S_out = 1 << 4,
  _S_trunc = 1 << 5,
  _S_noreplace = 1 << 6
};
__CPP2RUST_BITMASK(_Ios_Openmode)

enum _Ios_Iostate : int {
  _S_goodbit = 0,
  _S_badbit = 1,
  _S_eofbit = 1 << 1,
  _S_failbit = 1 << 2
};
__CPP2RUST_BITMASK(_Ios_Iostate)
#undef __CPP2RUST_BITMASK

enum _Ios_Seekdir : int { _S_beg = 0, _S_cur = 1, _S_end = 2 };

enum class io_errc { stream = 1 };
template <> struct is_error_code_enum<io_errc> : true_type {};

class __cpp2rust_iostream_category final : public error_category {
public:
  const char *name() const noexcept override { return "iostream"; }
  string message(int code) const override {
    return code == int(io_errc::stream) ? "iostream error" : "Unknown error";
  }
};
inline const error_category &iostream_category() noexcept {
  static const __cpp2rust_iostream_category category;
  return category;
}
inline error_code make_error_code(io_errc code) noexcept {
  return error_code(int(code), iostream_category());
}
inline error_condition make_error_condition(io_errc code) noexcept {
  return error_condition(int(code), iostream_category());
}

struct __cpp2rust_stream_word {
  int index;
  long number;
  void *pointer;
  __cpp2rust_stream_word *next;
};

class ios_base {
public:
  class failure : public system_error {
  public:
    explicit failure(const string &message,
                     const error_code &code = make_error_code(io_errc::stream))
        : system_error(code, message) {}
    explicit failure(const char *message,
                     const error_code &code = make_error_code(io_errc::stream))
        : system_error(code, message) {}
  };

  typedef _Ios_Fmtflags fmtflags;
  static constexpr fmtflags boolalpha = _S_boolalpha;
  static constexpr fmtflags dec = _S_dec;
  static constexpr fmtflags fixed = _S_fixed;
  static constexpr fmtflags hex = _S_hex;
  static constexpr fmtflags internal = _S_internal;
  static constexpr fmtflags left = _S_left;
  static constexpr fmtflags oct = _S_oct;
  static constexpr fmtflags right = _S_right;
  static constexpr fmtflags scientific = _S_scientific;
  static constexpr fmtflags showbase = _S_showbase;
  static constexpr fmtflags showpoint = _S_showpoint;
  static constexpr fmtflags showpos = _S_showpos;
  static constexpr fmtflags skipws = _S_skipws;
  static constexpr fmtflags unitbuf = _S_unitbuf;
  static constexpr fmtflags uppercase = _S_uppercase;
  static constexpr fmtflags adjustfield = _S_left | _S_right | _S_internal;
  static constexpr fmtflags basefield = _S_dec | _S_oct | _S_hex;
  static constexpr fmtflags floatfield = _S_scientific | _S_fixed;

  typedef _Ios_Iostate iostate;
  static constexpr iostate badbit = _S_badbit;
  static constexpr iostate eofbit = _S_eofbit;
  static constexpr iostate failbit = _S_failbit;
  static constexpr iostate goodbit = _S_goodbit;

  typedef _Ios_Openmode openmode;
  static constexpr openmode app = _S_app;
  static constexpr openmode ate = _S_ate;
  static constexpr openmode binary = _S_bin;
  static constexpr openmode in = _S_in;
  static constexpr openmode out = _S_out;
  static constexpr openmode trunc = _S_trunc;
#if __cplusplus >= 202100L
  static constexpr openmode noreplace = _S_noreplace;
#else
  static constexpr openmode __noreplace = _S_noreplace;
#endif

  typedef _Ios_Seekdir seekdir;
  static constexpr seekdir beg = _S_beg;
  static constexpr seekdir cur = _S_cur;
  static constexpr seekdir end = _S_end;

  class Init {
  public:
    Init() {}
    ~Init() {}
  };

  enum event { erase_event, imbue_event, copyfmt_event };
  typedef void (*event_callback)(event, ios_base &, int);

  ios_base(const ios_base &) = delete;
  ios_base &operator=(const ios_base &) = delete;
  virtual ~ios_base() {
    __notify(erase_event);
    __forget();
  }

  fmtflags flags() const { return flags_; }
  fmtflags flags(fmtflags flags) {
    fmtflags old = flags_;
    flags_ = flags;
    return old;
  }
  fmtflags setf(fmtflags flags) {
    fmtflags old = flags_;
    flags_ |= flags;
    return old;
  }
  fmtflags setf(fmtflags flags, fmtflags mask) {
    fmtflags old = flags_;
    flags_ = (flags_ & ~mask) | (flags & mask);
    return old;
  }
  void unsetf(fmtflags mask) { flags_ &= ~mask; }
  streamsize precision() const { return precision_; }
  streamsize precision(streamsize precision) {
    streamsize old = precision_;
    precision_ = precision;
    return old;
  }
  streamsize width() const { return width_; }
  streamsize width(streamsize width) {
    streamsize old = width_;
    width_ = width;
    return old;
  }
  static bool sync_with_stdio(bool sync = true) {
    static bool synced = true;
    bool old = synced;
    synced = sync;
    return old;
  }

  locale imbue(const locale &loc) {
    locale old = locale_;
    locale_ = loc;
    __notify(imbue_event);
    return old;
  }
  locale getloc() const { return locale_; }
  const locale &_M_getloc() const { return locale_; }

  static int xalloc() noexcept {
    static int next = 0;
    return next++;
  }
  long &iword(int index) {
    __cpp2rust_stream_word &word = __word(index);
    __check_word(index);
    return word.number;
  }
  void *&pword(int index) {
    __cpp2rust_stream_word &word = __word(index);
    __check_word(index);
    return word.pointer;
  }

  void register_callback(event_callback function, int index) {
    callbacks_ = new __callback{function, index, callbacks_};
  }

protected:
  ios_base()
      : flags_(skipws | dec), precision_(6), width_(0), state_(goodbit),
        exceptions_(goodbit), callbacks_(nullptr), words_(nullptr) {}

  struct __callback {
    event_callback function;
    int index;
    __callback *next;
  };

  void __notify(event event) {
    for (__callback *it = callbacks_; it != nullptr; it = it->next) {
      it->function(event, *this, it->index);
    }
  }
  void __forget() {
    while (callbacks_ != nullptr) {
      __callback *next = callbacks_->next;
      delete callbacks_;
      callbacks_ = next;
    }
    while (words_ != nullptr) {
      __cpp2rust_stream_word *next = words_->next;
      delete words_;
      words_ = next;
    }
  }
  // No word has a negative index, or can be so many away from the first.
  void __check_word(int index) {
    if (index < 0 || index == __INT_MAX__) {
      __cpp2rust_stream_word &word = __word(index);
      word.number = 0;
      word.pointer = nullptr;
      state_ |= badbit;
      if (exceptions_ & badbit) {
        throw failure("ios_base::iword", error_code(io_errc::stream));
      }
    }
  }
  __cpp2rust_stream_word &__word(int index) {
    for (__cpp2rust_stream_word *it = words_; it != nullptr; it = it->next) {
      if (it->index == index) {
        return *it;
      }
    }
    words_ = new __cpp2rust_stream_word{index, 0, nullptr, words_};
    return *words_;
  }
  // Of copyfmt.
  void __copy_format(const ios_base &other) {
    __forget();
    __callback **last = &callbacks_;
    for (__callback *it = other.callbacks_; it != nullptr; it = it->next) {
      *last = new __callback{it->function, it->index, nullptr};
      last = &(*last)->next;
    }
    for (__cpp2rust_stream_word *it = other.words_; it != nullptr;
         it = it->next) {
      __cpp2rust_stream_word &word = __word(it->index);
      word.number = it->number;
      word.pointer = it->pointer;
    }
    flags_ = other.flags_;
    precision_ = other.precision_;
    width_ = other.width_;
    locale_ = other.locale_;
  }
  void __swap_format(ios_base &other) {
    std::swap(flags_, other.flags_);
    std::swap(precision_, other.precision_);
    std::swap(width_, other.width_);
    std::swap(state_, other.state_);
    std::swap(exceptions_, other.exceptions_);
    std::swap(callbacks_, other.callbacks_);
    std::swap(words_, other.words_);
    std::swap(locale_, other.locale_);
  }

  fmtflags flags_;
  streamsize precision_;
  streamsize width_;
  iostate state_;
  iostate exceptions_;
  __callback *callbacks_;
  __cpp2rust_stream_word *words_;
  locale locale_;
};

#define __CPP2RUST_MANIPULATOR(Name, ...)                                      \
  inline ios_base &Name(ios_base &stream) {                                    \
    stream.__VA_ARGS__;                                                        \
    return stream;                                                             \
  }
__CPP2RUST_MANIPULATOR(boolalpha, setf(ios_base::boolalpha))
__CPP2RUST_MANIPULATOR(noboolalpha, unsetf(ios_base::boolalpha))
__CPP2RUST_MANIPULATOR(showbase, setf(ios_base::showbase))
__CPP2RUST_MANIPULATOR(noshowbase, unsetf(ios_base::showbase))
__CPP2RUST_MANIPULATOR(showpoint, setf(ios_base::showpoint))
__CPP2RUST_MANIPULATOR(noshowpoint, unsetf(ios_base::showpoint))
__CPP2RUST_MANIPULATOR(showpos, setf(ios_base::showpos))
__CPP2RUST_MANIPULATOR(noshowpos, unsetf(ios_base::showpos))
__CPP2RUST_MANIPULATOR(skipws, setf(ios_base::skipws))
__CPP2RUST_MANIPULATOR(noskipws, unsetf(ios_base::skipws))
__CPP2RUST_MANIPULATOR(uppercase, setf(ios_base::uppercase))
__CPP2RUST_MANIPULATOR(nouppercase, unsetf(ios_base::uppercase))
__CPP2RUST_MANIPULATOR(unitbuf, setf(ios_base::unitbuf))
__CPP2RUST_MANIPULATOR(nounitbuf, unsetf(ios_base::unitbuf))
__CPP2RUST_MANIPULATOR(internal,
                       setf(ios_base::internal, ios_base::adjustfield))
__CPP2RUST_MANIPULATOR(left, setf(ios_base::left, ios_base::adjustfield))
__CPP2RUST_MANIPULATOR(right, setf(ios_base::right, ios_base::adjustfield))
__CPP2RUST_MANIPULATOR(dec, setf(ios_base::dec, ios_base::basefield))
__CPP2RUST_MANIPULATOR(hex, setf(ios_base::hex, ios_base::basefield))
__CPP2RUST_MANIPULATOR(oct, setf(ios_base::oct, ios_base::basefield))
__CPP2RUST_MANIPULATOR(fixed, setf(ios_base::fixed, ios_base::floatfield))
__CPP2RUST_MANIPULATOR(scientific,
                       setf(ios_base::scientific, ios_base::floatfield))
__CPP2RUST_MANIPULATOR(hexfloat,
                       setf(ios_base::floatfield, ios_base::floatfield))
__CPP2RUST_MANIPULATOR(defaultfloat, unsetf(ios_base::floatfield))
#undef __CPP2RUST_MANIPULATOR
} // namespace std

#endif
