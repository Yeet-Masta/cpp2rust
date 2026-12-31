// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [locale.codecvt].
#ifndef _CODECVT_H
#define _CODECVT_H 1

#include <bits/locale_classes.h>
#include <climits>
#include <cwchar>

// Not a system header, even if one includes it.
# 15 "bits/codecvt.h"
namespace std {
class codecvt_base {
public:
  enum result { ok, partial, error, noconv };
};

// MB_CUR_MAX of a locale.
inline int __cpp2rust_max_bytes(const string &name) {
  if (__cpp2rust_is_classic(name)) {
    return 1;
  }
  __cpp2rust_c_locale guard(LC_CTYPE, name);
  return strcmp(nl_langinfo(CODESET), "UTF-8") == 0 ? 6 : 1;
}

// The conversions between code points and UTF-8 and UTF-16. Each returns the
// number of units, 0 if there aren't enough, or -1 for an error.
struct __cpp2rust_utf {
  template <class Byte>
  static int read_utf8(const Byte *from, const Byte *end, char32_t &c) {
    unsigned char first = static_cast<unsigned char>(*from);
    if (first < 0x80) {
      c = first;
      return 1;
    }
    int size = first < 0xc2   ? -1
               : first < 0xe0 ? 2
               : first < 0xf0 ? 3
               : first < 0xf5 ? 4
                              : -1;
    if (size < 0) {
      return -1;
    }
    char32_t value = first & (0x7f >> size);
    for (int i = 1; i < size; ++i) {
      if (from + i == end) {
        return 0;
      }
      unsigned char byte = static_cast<unsigned char>(from[i]);
      if ((byte & 0xc0) != 0x80 || (i == 1 && first == 0xe0 && byte < 0xa0) ||
          (i == 1 && first == 0xed && byte >= 0xa0) ||
          (i == 1 && first == 0xf0 && byte < 0x90) ||
          (i == 1 && first == 0xf4 && byte >= 0x90)) {
        return -1;
      }
      value = (value << 6) | (byte & 0x3f);
    }
    c = value;
    return size;
  }
  template <class Byte>
  static int write_utf8(char32_t c, Byte *to, const Byte *end) {
    if (c > 0x10ffff || (c >= 0xd800 && c < 0xe000)) {
      return -1;
    }
    int size = c < 0x80 ? 1 : c < 0x800 ? 2 : c < 0x10000 ? 3 : 4;
    if (end - to < size) {
      return 0;
    }
    if (size == 1) {
      to[0] = static_cast<Byte>(c);
      return 1;
    }
    for (int i = size - 1; i > 0; --i) {
      to[i] = static_cast<Byte>(0x80 | (c & 0x3f));
      c >>= 6;
    }
    to[0] = static_cast<Byte>(((0xf00 >> size) & 0xff) | c);
    return size;
  }
  template <class Unit>
  static int read_utf16(const Unit *from, const Unit *end, char32_t &c) {
    char32_t first = static_cast<char32_t>(from[0]);
    if (first < 0xd800 || (first >= 0xe000 && first < 0x10000)) {
      c = first;
      return 1;
    }
    if (first >= 0xdc00) {
      return -1;
    }
    if (from + 1 == end) {
      return 0;
    }
    char32_t second = static_cast<char32_t>(from[1]);
    if (second < 0xdc00 || second >= 0xe000) {
      return -1;
    }
    c = 0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00);
    return 2;
  }
  template <class Unit>
  static int write_utf16(char32_t c, Unit *to, const Unit *end) {
    int size = c < 0x10000 ? 1 : 2;
    if (end - to < size) {
      return 0;
    }
    if (size == 1) {
      to[0] = static_cast<Unit>(c);
    } else {
      to[0] = static_cast<Unit>(0xd800 + ((c - 0x10000) >> 10));
      to[1] = static_cast<Unit>(0xdc00 + ((c - 0x10000) & 0x3ff));
    }
    return size;
  }

  // Converts with read and write, as codecvt::in and codecvt::out.
  template <class From, class To, class Read, class Write>
  static codecvt_base::result
  convert(const From *from, const From *from_end, const From *&from_next,
          To *to, To *to_end, To *&to_next, Read read, Write write) {
    codecvt_base::result result = codecvt_base::ok;
    while (from != from_end) {
      char32_t c = 0;
      int consumed = read(from, from_end, c);
      if (consumed <= 0) {
        result = consumed == 0 ? codecvt_base::partial : codecvt_base::error;
        break;
      }
      int produced = write(c, to, to_end);
      if (produced <= 0) {
        result = produced == 0 ? codecvt_base::partial : codecvt_base::error;
        break;
      }
      from += consumed;
      to += produced;
    }
    from_next = from;
    to_next = to;
    return result;
  }
};

template <class Intern, class Extern, class State>
class __cpp2rust_codecvt : public locale::facet, public codecvt_base {
public:
  typedef Intern intern_type;
  typedef Extern extern_type;
  typedef State state_type;

  explicit __cpp2rust_codecvt(size_t references = 0)
      : locale::facet(references) {}

  result out(State &state, const Intern *from, const Intern *from_end,
             const Intern *&from_next, Extern *to, Extern *to_end,
             Extern *&to_next) const {
    return do_out(state, from, from_end, from_next, to, to_end, to_next);
  }
  result unshift(State &state, Extern *to, Extern *to_end,
                 Extern *&to_next) const {
    return do_unshift(state, to, to_end, to_next);
  }
  result in(State &state, const Extern *from, const Extern *from_end,
            const Extern *&from_next, Intern *to, Intern *to_end,
            Intern *&to_next) const {
    return do_in(state, from, from_end, from_next, to, to_end, to_next);
  }
  int encoding() const noexcept { return do_encoding(); }
  bool always_noconv() const noexcept { return do_always_noconv(); }
  int length(State &state, const Extern *from, const Extern *end,
             size_t max) const {
    return do_length(state, from, end, max);
  }
  int max_length() const noexcept { return do_max_length(); }

protected:
  ~__cpp2rust_codecvt() override {}
  virtual result do_out(State &, const Intern *from, const Intern *,
                        const Intern *&from_next, Extern *to, Extern *,
                        Extern *&to_next) const {
    from_next = from;
    to_next = to;
    return noconv;
  }
  virtual result do_unshift(State &, Extern *to, Extern *,
                            Extern *&to_next) const {
    to_next = to;
    return noconv;
  }
  virtual result do_in(State &, const Extern *from, const Extern *,
                       const Extern *&from_next, Intern *to, Intern *,
                       Intern *&to_next) const {
    from_next = from;
    to_next = to;
    return noconv;
  }
  virtual int do_encoding() const noexcept { return 1; }
  virtual bool do_always_noconv() const noexcept { return true; }
  virtual int do_length(State &, const Extern *from, const Extern *end,
                        size_t max) const {
    size_t size = static_cast<size_t>(end - from);
    return static_cast<int>(size < max ? size : max);
  }
  virtual int do_max_length() const noexcept { return 1; }
};

template <class Intern, class Extern, class State>
class codecvt : public __cpp2rust_codecvt<Intern, Extern, State> {
public:
  static locale::id id;
  explicit codecvt(size_t references = 0)
      : __cpp2rust_codecvt<Intern, Extern, State>(references) {}

protected:
  ~codecvt() override {}
};
template <class Intern, class Extern, class State>
locale::id codecvt<Intern, Extern, State>::id;

template <>
class codecvt<char, char, mbstate_t>
    : public __cpp2rust_codecvt<char, char, mbstate_t> {
public:
  static locale::id id;
  explicit codecvt(size_t references = 0) : __cpp2rust_codecvt(references) {}

protected:
  codecvt(const string &, size_t references) : __cpp2rust_codecvt(references) {}
  ~codecvt() override {}
};
inline locale::id codecvt<char, char, mbstate_t>::id(locale::__category{
    locale::ctype});

// Of the multibyte characters of the locale.
template <>
class codecvt<wchar_t, char, mbstate_t>
    : public __cpp2rust_codecvt<wchar_t, char, mbstate_t> {
public:
  static locale::id id;
  explicit codecvt(size_t references = 0)
      : __cpp2rust_codecvt(references), name_("C") {}

protected:
  codecvt(const string &name, size_t references)
      : __cpp2rust_codecvt(references), name_(name) {}
  ~codecvt() override {}

  result do_out(mbstate_t &state, const wchar_t *from, const wchar_t *from_end,
                const wchar_t *&from_next, char *to, char *to_end,
                char *&to_next) const override {
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    result result = ok;
    while (from != from_end) {
      char bytes[MB_LEN_MAX];
      mbstate_t old = state;
      size_t size = wcrtomb(bytes, *from, &state);
      if (size == static_cast<size_t>(-1)) {
        result = error;
        break;
      }
      if (static_cast<size_t>(to_end - to) < size) {
        state = old;
        result = partial;
        break;
      }
      for (size_t i = 0; i < size; ++i) {
        *to = bytes[i];
        ++to;
      }
      ++from;
    }
    from_next = from;
    to_next = to;
    return result;
  }
  result do_unshift(mbstate_t &, char *to, char *,
                    char *&to_next) const override {
    to_next = to;
    return noconv;
  }
  result do_in(mbstate_t &state, const char *from, const char *from_end,
               const char *&from_next, wchar_t *to, wchar_t *to_end,
               wchar_t *&to_next) const override {
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    result result = ok;
    while (from != from_end) {
      if (to == to_end) {
        result = partial;
        break;
      }
      mbstate_t old = state;
      wchar_t c = 0;
      size_t size =
          mbrtowc(&c, from, static_cast<size_t>(from_end - from), &state);
      if (size == static_cast<size_t>(-1) || size == static_cast<size_t>(-2)) {
        state = old;
        result = size == static_cast<size_t>(-1) ? error : partial;
        break;
      }
      *to = c;
      ++to;
      from += size == 0 ? 1 : size;
    }
    from_next = from;
    to_next = to;
    return result;
  }
  int do_encoding() const noexcept override {
    return __cpp2rust_max_bytes(name_) == 1 ? 1 : 0;
  }
  bool do_always_noconv() const noexcept override { return false; }
  int do_length(mbstate_t &state, const char *from, const char *end,
                size_t max) const override {
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    const char *next = from;
    for (; next != end && max > 0; --max) {
      mbstate_t old = state;
      size_t size =
          mbrtowc(nullptr, next, static_cast<size_t>(end - next), &state);
      if (size == static_cast<size_t>(-1) || size == static_cast<size_t>(-2)) {
        state = old;
        break;
      }
      next += size == 0 ? 1 : size;
    }
    return static_cast<int>(next - from);
  }
  int do_max_length() const noexcept override {
    return __cpp2rust_max_bytes(name_);
  }

private:
  string name_;
};
inline locale::id codecvt<wchar_t, char, mbstate_t>::id(locale::__category{
    locale::ctype});

// Between UTF-8 and UTF-16 or UTF-32.
template <class Intern, class Extern>
class __cpp2rust_unicode_codecvt
    : public __cpp2rust_codecvt<Intern, Extern, mbstate_t> {
public:
  explicit __cpp2rust_unicode_codecvt(size_t references = 0)
      : __cpp2rust_codecvt<Intern, Extern, mbstate_t>(references) {}

protected:
  typedef codecvt_base::result result;
  ~__cpp2rust_unicode_codecvt() override {}

  static int __read(const Intern *from, const Intern *end, char32_t &c) {
    if constexpr (sizeof(Intern) == 2) {
      return __cpp2rust_utf::read_utf16(from, end, c);
    } else {
      c = static_cast<char32_t>(*from);
      return 1;
    }
  }
  static int __write(char32_t c, Intern *to, const Intern *end) {
    if constexpr (sizeof(Intern) == 2) {
      return __cpp2rust_utf::write_utf16(c, to, end);
    } else {
      if (to == end) {
        return 0;
      }
      *to = static_cast<Intern>(c);
      return 1;
    }
  }
  result do_out(mbstate_t &, const Intern *from, const Intern *from_end,
                const Intern *&from_next, Extern *to, Extern *to_end,
                Extern *&to_next) const override {
    return __cpp2rust_utf::convert(from, from_end, from_next, to, to_end,
                                   to_next, __read,
                                   __cpp2rust_utf::write_utf8<Extern>);
  }
  result do_in(mbstate_t &, const Extern *from, const Extern *from_end,
               const Extern *&from_next, Intern *to, Intern *to_end,
               Intern *&to_next) const override {
    return __cpp2rust_utf::convert(from, from_end, from_next, to, to_end,
                                   to_next, __cpp2rust_utf::read_utf8<Extern>,
                                   __write);
  }
  int do_encoding() const noexcept override { return 0; }
  bool do_always_noconv() const noexcept override { return false; }
  int do_length(mbstate_t &, const Extern *from, const Extern *end,
                size_t max) const override {
    const Extern *next = from;
    while (next != end) {
      char32_t c = 0;
      int size = __cpp2rust_utf::read_utf8(next, end, c);
      size_t units = sizeof(Intern) == 2 && c >= 0x10000 ? 2 : 1;
      if (size <= 0 || max < units) {
        break;
      }
      max -= units;
      next += size;
    }
    return static_cast<int>(next - from);
  }
  int do_max_length() const noexcept override { return 4; }
};
#define __CPP2RUST_UNICODE_CODECVT(Intern, Extern)                             \
  template <>                                                                  \
  class codecvt<Intern, Extern, mbstate_t>                                     \
      : public __cpp2rust_unicode_codecvt<Intern, Extern> {                    \
  public:                                                                      \
    static locale::id id;                                                      \
    explicit codecvt(size_t references = 0)                                    \
        : __cpp2rust_unicode_codecvt<Intern, Extern>(references) {}            \
                                                                               \
  protected:                                                                   \
    codecvt(const string &, size_t references)                                 \
        : __cpp2rust_unicode_codecvt<Intern, Extern>(references) {}            \
    ~codecvt() override {}                                                     \
  };                                                                           \
  inline locale::id codecvt<Intern, Extern, mbstate_t>::id(                    \
      locale::__category{locale::ctype});
__CPP2RUST_UNICODE_CODECVT(char16_t, char)
__CPP2RUST_UNICODE_CODECVT(char32_t, char)
#ifdef _GLIBCXX_USE_CHAR8_T
__CPP2RUST_UNICODE_CODECVT(char16_t, char8_t)
__CPP2RUST_UNICODE_CODECVT(char32_t, char8_t)
#endif
#undef __CPP2RUST_UNICODE_CODECVT

template <class Intern, class Extern, class State>
class codecvt_byname : public codecvt<Intern, Extern, State> {
public:
  explicit codecvt_byname(const char *name, size_t references = 0)
      : codecvt<Intern, Extern, State>(string(name), references) {}
  explicit codecvt_byname(const string &name, size_t references = 0)
      : codecvt<Intern, Extern, State>(name, references) {}

protected:
  ~codecvt_byname() override {}
};
template <class I, class E, class S>
struct __cpp2rust_facet_by_name<codecvt<I, E, S>> {
  typedef codecvt_byname<I, E, S> type;
};
__CPP2RUST_FACET(ctype, codecvt<char, char, mbstate_t>)
__CPP2RUST_FACET(ctype, codecvt<wchar_t, char, mbstate_t>)
__CPP2RUST_FACET(ctype, codecvt<char16_t, char, mbstate_t>)
__CPP2RUST_FACET(ctype, codecvt<char32_t, char, mbstate_t>)
#ifdef _GLIBCXX_USE_CHAR8_T
__CPP2RUST_FACET(ctype, codecvt<char16_t, char8_t, mbstate_t>)
__CPP2RUST_FACET(ctype, codecvt<char32_t, char8_t, mbstate_t>)
#endif
} // namespace std

#endif
