// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [category.ctype], without the conversions of <bits/codecvt.h>, and
// [category.numeric].
#ifndef _LOCALE_FACETS_H
#define _LOCALE_FACETS_H 1

#include <bits/ios_base.h>
#include <bits/locale_classes.h>
#include <bits/localefwd.h>
#include <bits/streambuf_iterator.h>
#include <cctype>
#include <cfloat>
#include <climits>
#include <cstdio>
#include <cstdlib>
#include <cwchar>
#include <cwctype>
#include <limits>
#include <streambuf>

// Not a system header, even if one includes it.
# 26 "bits/locale_facets.h"
namespace std {
struct ctype_base {
  typedef const int *__to_type;
  typedef unsigned short mask;
  static constexpr mask upper = 1 << 8;
  static constexpr mask lower = 1 << 9;
  static constexpr mask alpha = 1 << 10;
  static constexpr mask digit = 1 << 11;
  static constexpr mask xdigit = 1 << 12;
  static constexpr mask space = 1 << 13;
  static constexpr mask print = 1 << 14;
  static constexpr mask graph = (1 << 10) | (1 << 11) | (1 << 2);
  static constexpr mask cntrl = 1 << 1;
  static constexpr mask punct = 1 << 2;
  static constexpr mask alnum = (1 << 10) | (1 << 11);
  static constexpr mask blank = 1;

  static mask __classic_mask(int c) {
    if (c >= 'a' && c <= 'z') {
      return mask(lower | alpha | print | (c <= 'f' ? xdigit : 0));
    }
    if (c >= 'A' && c <= 'Z') {
      return mask(upper | alpha | print | (c <= 'F' ? xdigit : 0));
    }
    if (c >= '0' && c <= '9') {
      return digit | xdigit | print;
    }
    if (c == ' ') {
      return space | blank | print;
    }
    if (c == '\t') {
      return space | blank | cntrl;
    }
    if (c >= '\n' && c <= '\r') {
      return space | cntrl;
    }
    if ((c >= 0 && c < ' ') || c == 127) {
      return cntrl;
    }
    return c > ' ' && c < 127 ? mask(punct | print) : mask(0);
  }
};

struct __cpp2rust_ctype_table {
  ctype_base::mask masks[256];

  __cpp2rust_ctype_table() {
    for (int c = 0; c < 256; ++c) {
      masks[c] = ctype_base::__classic_mask(c);
    }
  }
  // Of the locale that the C library uses.
  void use_c_library() {
    for (int c = 0; c < 256; ++c) {
      int mask = 0;
      mask |= isupper(c) ? ctype_base::upper : 0;
      mask |= islower(c) ? ctype_base::lower : 0;
      mask |= isalpha(c) ? ctype_base::alpha : 0;
      mask |= isdigit(c) ? ctype_base::digit : 0;
      mask |= isxdigit(c) ? ctype_base::xdigit : 0;
      mask |= isspace(c) ? ctype_base::space : 0;
      mask |= isprint(c) ? ctype_base::print : 0;
      mask |= iscntrl(c) ? ctype_base::cntrl : 0;
      mask |= ispunct(c) ? ctype_base::punct : 0;
      mask |= isblank(c) ? ctype_base::blank : 0;
      masks[c] = ctype_base::mask(mask);
    }
  }
};

// [locale.ctype]. Only char and wchar_t have a facet in every locale.
template <class C> class ctype : public locale::facet, public ctype_base {
public:
  typedef C char_type;
  static locale::id id;

  explicit ctype(size_t references = 0) : locale::facet(references) {}

  bool is(mask kinds, C c) const { return do_is(kinds, c); }
  const C *is(const C *begin, const C *end, mask *kinds) const {
    return do_is(begin, end, kinds);
  }
  const C *scan_is(mask kinds, const C *begin, const C *end) const {
    return do_scan_is(kinds, begin, end);
  }
  const C *scan_not(mask kinds, const C *begin, const C *end) const {
    return do_scan_not(kinds, begin, end);
  }
  C toupper(C c) const { return do_toupper(c); }
  const C *toupper(C *begin, const C *end) const {
    return do_toupper(begin, end);
  }
  C tolower(C c) const { return do_tolower(c); }
  const C *tolower(C *begin, const C *end) const {
    return do_tolower(begin, end);
  }
  C widen(char c) const { return do_widen(c); }
  const char *widen(const char *begin, const char *end, C *to) const {
    return do_widen(begin, end, to);
  }
  char narrow(C c, char other) const { return do_narrow(c, other); }
  const C *narrow(const C *begin, const C *end, char other, char *to) const {
    return do_narrow(begin, end, other, to);
  }

protected:
  ~ctype() override {}
  virtual bool do_is(mask kinds, C c) const = 0;
  virtual const C *do_is(const C *begin, const C *end, mask *kinds) const = 0;
  virtual const C *do_scan_is(mask kinds, const C *begin,
                              const C *end) const = 0;
  virtual const C *do_scan_not(mask kinds, const C *begin,
                               const C *end) const = 0;
  virtual C do_toupper(C) const = 0;
  virtual const C *do_toupper(C *begin, const C *end) const = 0;
  virtual C do_tolower(C) const = 0;
  virtual const C *do_tolower(C *begin, const C *end) const = 0;
  virtual C do_widen(char) const = 0;
  virtual const char *do_widen(const char *begin, const char *end,
                               C *to) const = 0;
  virtual char do_narrow(C, char other) const = 0;
  virtual const C *do_narrow(const C *begin, const C *end, char other,
                             char *to) const = 0;
};
template <class C> locale::id ctype<C>::id;

template <> class ctype<char> : public locale::facet, public ctype_base {
public:
  typedef char char_type;
  static locale::id id;
  static constexpr size_t table_size = 256;

  explicit ctype(const mask *table = nullptr, bool del = false,
                 size_t references = 0)
      : locale::facet(references),
        table_(table != nullptr ? table : classic_table()),
        owned_(table != nullptr && del ? table : nullptr) {}

  bool is(mask kinds, char c) const {
    return (table_[static_cast<unsigned char>(c)] & kinds) != 0;
  }
  const char *is(const char *begin, const char *end, mask *kinds) const {
    for (; begin != end; ++begin) {
      *kinds = table_[static_cast<unsigned char>(*begin)];
      ++kinds;
    }
    return end;
  }
  const char *scan_is(mask kinds, const char *begin, const char *end) const {
    while (begin != end && !is(kinds, *begin)) {
      ++begin;
    }
    return begin;
  }
  const char *scan_not(mask kinds, const char *begin, const char *end) const {
    while (begin != end && is(kinds, *begin)) {
      ++begin;
    }
    return begin;
  }
  char toupper(char c) const { return do_toupper(c); }
  const char *toupper(char *begin, const char *end) const {
    return do_toupper(begin, end);
  }
  char tolower(char c) const { return do_tolower(c); }
  const char *tolower(char *begin, const char *end) const {
    return do_tolower(begin, end);
  }
  char widen(char c) const { return do_widen(c); }
  const char *widen(const char *begin, const char *end, char *to) const {
    return do_widen(begin, end, to);
  }
  char narrow(char c, char other) const { return do_narrow(c, other); }
  const char *narrow(const char *begin, const char *end, char other,
                     char *to) const {
    return do_narrow(begin, end, other, to);
  }

  const mask *table() const noexcept { return table_; }
  static const mask *classic_table() noexcept {
    static const __cpp2rust_ctype_table table;
    return table.masks;
  }

protected:
  ~ctype() override {
    if (owned_ != nullptr) {
      delete[] owned_;
    }
  }
  virtual char do_toupper(char c) const {
    return c >= 'a' && c <= 'z' ? char(c - 'a' + 'A') : c;
  }
  virtual const char *do_toupper(char *begin, const char *end) const {
    for (; begin != end; ++begin) {
      *begin = do_toupper(*begin);
    }
    return end;
  }
  virtual char do_tolower(char c) const {
    return c >= 'A' && c <= 'Z' ? char(c - 'A' + 'a') : c;
  }
  virtual const char *do_tolower(char *begin, const char *end) const {
    for (; begin != end; ++begin) {
      *begin = do_tolower(*begin);
    }
    return end;
  }
  virtual char do_widen(char c) const { return c; }
  virtual const char *do_widen(const char *begin, const char *end,
                               char *to) const {
    for (; begin != end; ++begin) {
      *to = do_widen(*begin);
      ++to;
    }
    return end;
  }
  virtual char do_narrow(char c, char) const { return c; }
  virtual const char *do_narrow(const char *begin, const char *end, char other,
                                char *to) const {
    for (; begin != end; ++begin) {
      *to = do_narrow(*begin, other);
      ++to;
    }
    return end;
  }

  void __use_table(const mask *table) { table_ = table; }

private:
  const mask *table_;
  const mask *owned_;
};
inline locale::id ctype<char>::id(locale::__category{locale::ctype});

template <> class ctype<wchar_t> : public locale::facet, public ctype_base {
public:
  typedef wchar_t char_type;
  static locale::id id;

  explicit ctype(size_t references = 0)
      : locale::facet(references), name_("C") {}

  bool is(mask kinds, wchar_t c) const { return do_is(kinds, c); }
  const wchar_t *is(const wchar_t *begin, const wchar_t *end,
                    mask *kinds) const {
    return do_is(begin, end, kinds);
  }
  const wchar_t *scan_is(mask kinds, const wchar_t *begin,
                         const wchar_t *end) const {
    return do_scan_is(kinds, begin, end);
  }
  const wchar_t *scan_not(mask kinds, const wchar_t *begin,
                          const wchar_t *end) const {
    return do_scan_not(kinds, begin, end);
  }
  wchar_t toupper(wchar_t c) const { return do_toupper(c); }
  const wchar_t *toupper(wchar_t *begin, const wchar_t *end) const {
    return do_toupper(begin, end);
  }
  wchar_t tolower(wchar_t c) const { return do_tolower(c); }
  const wchar_t *tolower(wchar_t *begin, const wchar_t *end) const {
    return do_tolower(begin, end);
  }
  wchar_t widen(char c) const { return do_widen(c); }
  const char *widen(const char *begin, const char *end, wchar_t *to) const {
    return do_widen(begin, end, to);
  }
  char narrow(wchar_t c, char other) const { return do_narrow(c, other); }
  const wchar_t *narrow(const wchar_t *begin, const wchar_t *end, char other,
                        char *to) const {
    return do_narrow(begin, end, other, to);
  }

protected:
  ctype(const string &name, size_t references)
      : locale::facet(references), name_(name) {}
  ~ctype() override {}

  virtual bool do_is(mask kinds, wchar_t c) const {
    if (__is_ascii(c) || __cpp2rust_is_classic(name_)) {
      return ((__is_ascii(c) ? __classic_mask(c) : 0) & kinds) != 0;
    }
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    return (__mask_of(c) & kinds) != 0;
  }
  virtual const wchar_t *do_is(const wchar_t *begin, const wchar_t *end,
                               mask *kinds) const {
    static constexpr mask all[] = {upper, lower, alpha, digit, xdigit,
                                   space, print, cntrl, punct, blank};
    for (; begin != end; ++begin) {
      int found = 0;
      for (mask it : all) {
        found |= do_is(it, *begin) ? it : 0;
      }
      *kinds = mask(found);
      ++kinds;
    }
    return end;
  }
  virtual const wchar_t *do_scan_is(mask kinds, const wchar_t *begin,
                                    const wchar_t *end) const {
    while (begin != end && !do_is(kinds, *begin)) {
      ++begin;
    }
    return begin;
  }
  virtual const wchar_t *do_scan_not(mask kinds, const wchar_t *begin,
                                     const wchar_t *end) const {
    while (begin != end && do_is(kinds, *begin)) {
      ++begin;
    }
    return begin;
  }
  virtual wchar_t do_toupper(wchar_t c) const {
    if (__is_ascii(c) || __cpp2rust_is_classic(name_)) {
      return c >= L'a' && c <= L'z' ? wchar_t(c - L'a' + L'A') : c;
    }
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    return static_cast<wchar_t>(towupper(static_cast<wint_t>(c)));
  }
  virtual const wchar_t *do_toupper(wchar_t *begin, const wchar_t *end) const {
    for (; begin != end; ++begin) {
      *begin = do_toupper(*begin);
    }
    return end;
  }
  virtual wchar_t do_tolower(wchar_t c) const {
    if (__is_ascii(c) || __cpp2rust_is_classic(name_)) {
      return c >= L'A' && c <= L'Z' ? wchar_t(c - L'A' + L'a') : c;
    }
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    return static_cast<wchar_t>(towlower(static_cast<wint_t>(c)));
  }
  virtual const wchar_t *do_tolower(wchar_t *begin, const wchar_t *end) const {
    for (; begin != end; ++begin) {
      *begin = do_tolower(*begin);
    }
    return end;
  }
  virtual wchar_t do_widen(char c) const {
    unsigned char byte = static_cast<unsigned char>(c);
    if (byte < 128) {
      return static_cast<wchar_t>(byte);
    }
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    return static_cast<wchar_t>(btowc(byte));
  }
  virtual const char *do_widen(const char *begin, const char *end,
                               wchar_t *to) const {
    for (; begin != end; ++begin) {
      *to = do_widen(*begin);
      ++to;
    }
    return end;
  }
  virtual char do_narrow(wchar_t c, char other) const {
    if (__is_ascii(c)) {
      return static_cast<char>(c);
    }
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    int byte = wctob(static_cast<wint_t>(c));
    return byte == EOF ? other : static_cast<char>(byte);
  }
  virtual const wchar_t *do_narrow(const wchar_t *begin, const wchar_t *end,
                                   char other, char *to) const {
    for (; begin != end; ++begin) {
      *to = do_narrow(*begin, other);
      ++to;
    }
    return end;
  }

private:
  static bool __is_ascii(wchar_t c) { return c >= 0 && c < 128; }
  static int __mask_of(wchar_t wide) {
    wint_t c = static_cast<wint_t>(wide);
    int mask = 0;
    mask |= iswupper(c) ? upper : 0;
    mask |= iswlower(c) ? lower : 0;
    mask |= iswalpha(c) ? alpha : 0;
    mask |= iswdigit(c) ? digit : 0;
    mask |= iswxdigit(c) ? xdigit : 0;
    mask |= iswspace(c) ? space : 0;
    mask |= iswprint(c) ? print : 0;
    mask |= iswcntrl(c) ? cntrl : 0;
    mask |= iswpunct(c) ? punct : 0;
    mask |= iswblank(c) ? blank : 0;
    return mask;
  }
  string name_;
};
inline locale::id ctype<wchar_t>::id(locale::__category{locale::ctype});

template <class C> class ctype_byname : public ctype<C> {
public:
  typedef typename ctype<C>::mask mask;
  explicit ctype_byname(const char *name, size_t references = 0)
      : ctype<C>(string(name), references) {}
  explicit ctype_byname(const string &name, size_t references = 0)
      : ctype<C>(name, references) {}

protected:
  ~ctype_byname() override {}
};
template <> class ctype_byname<char> : public ctype<char> {
public:
  explicit ctype_byname(const char *name, size_t references = 0)
      : ctype_byname(string(name), references) {}
  explicit ctype_byname(const string &name, size_t references = 0)
      : ctype<char>(nullptr, false, references), name_(name),
        is_classic_(__cpp2rust_is_classic(name)) {
    if (!is_classic_) {
      __cpp2rust_c_locale guard(LC_CTYPE, name_);
      masks_.use_c_library();
      __use_table(masks_.masks);
    }
  }

protected:
  ~ctype_byname() override {}
  char do_toupper(char c) const override {
    if (is_classic_) {
      return ctype<char>::do_toupper(c);
    }
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    return static_cast<char>(::toupper(static_cast<unsigned char>(c)));
  }
  char do_tolower(char c) const override {
    if (is_classic_) {
      return ctype<char>::do_tolower(c);
    }
    __cpp2rust_c_locale guard(LC_CTYPE, name_);
    return static_cast<char>(::tolower(static_cast<unsigned char>(c)));
  }

private:
  string name_;
  bool is_classic_;
  __cpp2rust_ctype_table masks_;
};
template <class C> struct __cpp2rust_facet_by_name<ctype<C>> {
  typedef ctype_byname<C> type;
};
__CPP2RUST_FACET(ctype, ctype<char>)
__CPP2RUST_FACET(ctype, ctype<wchar_t>)

// [classification].
#define __CPP2RUST_IS(Name)                                                    \
  template <class C> bool is##Name(C c, const locale &loc) {                   \
    return use_facet<ctype<C>>(loc).is(ctype_base::Name, c);                   \
  }
__CPP2RUST_IS(space)
__CPP2RUST_IS(print)
__CPP2RUST_IS(cntrl)
__CPP2RUST_IS(upper)
__CPP2RUST_IS(lower)
__CPP2RUST_IS(alpha)
__CPP2RUST_IS(digit)
__CPP2RUST_IS(punct)
__CPP2RUST_IS(xdigit)
__CPP2RUST_IS(alnum)
__CPP2RUST_IS(graph)
__CPP2RUST_IS(blank)
#undef __CPP2RUST_IS
template <class C> C toupper(C c, const locale &loc) {
  return use_facet<ctype<C>>(loc).toupper(c);
}
template <class C> C tolower(C c, const locale &loc) {
  return use_facet<ctype<C>>(loc).tolower(c);
}

template <class C> basic_string<C> __cpp2rust_widen(const char *text) {
  basic_string<C> result;
  for (; *text != '\0'; ++text) {
    result.push_back(static_cast<C>(*text));
  }
  return result;
}
// Of a locale of the C library, which is the one that it uses.
inline void __cpp2rust_from_locale(const char *text, string &result) {
  result = text;
}
inline void __cpp2rust_from_locale(const char *text, wstring &result) {
  size_t size = mbstowcs(nullptr, text, 0);
  vector<wchar_t> chars(size == size_t(-1) ? 1 : size + 1);
  if (size != size_t(-1)) {
    mbstowcs(chars.data(), text, chars.size());
  }
  result = chars.data();
}
// The character that an item of nl_langinfo has, if it is one.
template <class C> C __cpp2rust_character(const char *text, char other) {
  basic_string<C> chars;
  __cpp2rust_from_locale(text, chars);
  return chars.size() == 1 ? chars[0] : static_cast<C>(other);
}
// The sizes of the groups, none for those of nl_langinfo that aren't set.
inline string __cpp2rust_grouping(const char *grouping) {
  string result = grouping;
  return !result.empty() && (result[0] <= 0 || result[0] == CHAR_MAX) ? string()
                                                                      : result;
}

// [locale.numpunct].
_GLIBCXX_BEGIN_NAMESPACE_CXX11
template <class C> class numpunct : public locale::facet {
public:
  typedef C char_type;
  typedef basic_string<C> string_type;
  static locale::id id;

  explicit numpunct(size_t references = 0)
      : locale::facet(references), point_('.'), separator_(',') {}

  C decimal_point() const { return do_decimal_point(); }
  C thousands_sep() const { return do_thousands_sep(); }
  string grouping() const { return do_grouping(); }
  string_type truename() const { return do_truename(); }
  string_type falsename() const { return do_falsename(); }

protected:
  ~numpunct() override {}
  virtual C do_decimal_point() const { return point_; }
  virtual C do_thousands_sep() const { return separator_; }
  virtual string do_grouping() const { return grouping_; }
  virtual string_type do_truename() const {
    return __cpp2rust_widen<C>("true");
  }
  virtual string_type do_falsename() const {
    return __cpp2rust_widen<C>("false");
  }

  C point_;
  C separator_;
  string grouping_;
};
template <class C>
locale::id numpunct<C>::id(locale::__category{locale::numeric});

template <class C> class numpunct_byname : public numpunct<C> {
public:
  typedef C char_type;
  typedef basic_string<C> string_type;

  explicit numpunct_byname(const char *name, size_t references = 0)
      : numpunct_byname(string(name), references) {}
  explicit numpunct_byname(const string &name, size_t references = 0)
      : numpunct<C>(references) {
    if (!__cpp2rust_is_classic(name)) {
      __cpp2rust_c_locale characters(LC_CTYPE, name);
      __cpp2rust_c_locale guard(LC_NUMERIC, name);
      this->point_ = __cpp2rust_character<C>(nl_langinfo(RADIXCHAR), '.');
      const char *separator = nl_langinfo(THOUSEP);
      if (*separator != '\0') {
        this->separator_ = __cpp2rust_character<C>(separator, ',');
        this->grouping_ = __cpp2rust_grouping(nl_langinfo(GROUPING));
      }
    }
  }

protected:
  ~numpunct_byname() override {}
};
_GLIBCXX_END_NAMESPACE_CXX11
template <class C> struct __cpp2rust_facet_by_name<numpunct<C>> {
  typedef numpunct_byname<C> type;
};
__CPP2RUST_FACET(numeric, numpunct<char>)
__CPP2RUST_FACET(numeric, numpunct<wchar_t>)

// Of <format>, which can use the facets of a locale.
#define __CPP2RUST_LOCALE_FACETS 1

// Whether numbers have separators at all.
inline bool __cpp2rust_has_groups(const string &grouping) {
  return !grouping.empty() && grouping[0] > 0 && grouping[0] != CHAR_MAX;
}
// Puts separators into the digits, from the last group to the first.
template <class C>
basic_string<C> __cpp2rust_group(const basic_string<C> &digits, C separator,
                                 const string &grouping) {
  if (grouping.empty()) {
    return digits;
  }
  basic_string<C> reversed;
  size_t group = 0;
  int count = 0;
  for (size_t i = digits.size(); i > 0; --i) {
    char size = grouping[group];
    if (size > 0 && size != CHAR_MAX && count == size) {
      reversed.push_back(separator);
      count = 0;
      if (group + 1 < grouping.size()) {
        ++group;
      }
    }
    reversed.push_back(digits[i - 1]);
    ++count;
  }
  return basic_string<C>(reversed.rbegin(), reversed.rend());
}
// Whether the sizes of the groups that were read, the first of which may be
// smaller, are those of the locale.
inline bool __cpp2rust_check_groups(const vector<int> &sizes,
                                    const string &grouping) {
  size_t group = 0;
  for (size_t i = sizes.size(); i > 0; --i) {
    char size = grouping[group];
    if (size <= 0 || size == CHAR_MAX) {
      return i == 1;
    }
    if (i == 1 ? sizes[0] > size : sizes[i - 1] != size) {
      return false;
    }
    if (group + 1 < grouping.size()) {
      ++group;
    }
  }
  return true;
}

// Writes text with the width of the stream. The fill goes after the first
// `prefix` characters if it is internal.
template <class C, class Out>
Out __cpp2rust_put(Out out, ios_base &stream, C fill,
                   const basic_string<C> &text, size_t prefix) {
  streamsize width = stream.width();
  size_t padding = width > static_cast<streamsize>(text.size())
                       ? static_cast<size_t>(width) - text.size()
                       : 0;
  stream.width(0);
  ios_base::fmtflags adjust = stream.flags() & ios_base::adjustfield;
  size_t before = adjust == ios_base::left       ? text.size()
                  : adjust == ios_base::internal ? prefix
                                                 : 0;
  for (size_t i = 0; i <= text.size(); ++i) {
    if (i == before) {
      for (; padding > 0; --padding) {
        *out = fill;
        ++out;
      }
    }
    if (i < text.size()) {
      *out = text[i];
      ++out;
    }
  }
  return out;
}

// [locale.nm.put].
template <class C, class Out> class num_put : public locale::facet {
public:
  typedef C char_type;
  typedef Out iter_type;
  static locale::id id;

  explicit num_put(size_t references = 0) : locale::facet(references) {}

  Out put(Out out, ios_base &stream, C fill, bool value) const {
    return do_put(out, stream, fill, value);
  }
  Out put(Out out, ios_base &stream, C fill, long value) const {
    return do_put(out, stream, fill, value);
  }
  Out put(Out out, ios_base &stream, C fill, long long value) const {
    return do_put(out, stream, fill, value);
  }
  Out put(Out out, ios_base &stream, C fill, unsigned long value) const {
    return do_put(out, stream, fill, value);
  }
  Out put(Out out, ios_base &stream, C fill, unsigned long long value) const {
    return do_put(out, stream, fill, value);
  }
  Out put(Out out, ios_base &stream, C fill, double value) const {
    return do_put(out, stream, fill, value);
  }
  Out put(Out out, ios_base &stream, C fill, long double value) const {
    return do_put(out, stream, fill, value);
  }
  Out put(Out out, ios_base &stream, C fill, const void *value) const {
    return do_put(out, stream, fill, value);
  }

protected:
  ~num_put() override {}
  virtual Out do_put(Out out, ios_base &stream, C fill, bool value) const {
    if ((stream.flags() & ios_base::boolalpha) == ios_base::fmtflags(0)) {
      return do_put(out, stream, fill, static_cast<long>(value));
    }
    const numpunct<C> &names = use_facet<numpunct<C>>(stream._M_getloc());
    return __cpp2rust_put<C>(out, stream, fill,
                             value ? names.truename() : names.falsename(), 0);
  }
  virtual Out do_put(Out out, ios_base &stream, C fill, long value) const {
    return __put_signed(out, stream, fill, value);
  }
  virtual Out do_put(Out out, ios_base &stream, C fill, long long value) const {
    return __put_signed(out, stream, fill, value);
  }
  virtual Out do_put(Out out, ios_base &stream, C fill,
                     unsigned long value) const {
    return __put_integer(out, stream, fill, value, "");
  }
  virtual Out do_put(Out out, ios_base &stream, C fill,
                     unsigned long long value) const {
    return __put_integer(out, stream, fill, value, "");
  }
  virtual Out do_put(Out out, ios_base &stream, C fill, double value) const {
    return __put_float(out, stream, fill, value, "");
  }
  virtual Out do_put(Out out, ios_base &stream, C fill,
                     long double value) const {
    return __put_float(out, stream, fill, value, "L");
  }
  virtual Out do_put(Out out, ios_base &stream, C fill,
                     const void *value) const {
    ios_base::fmtflags flags = stream.flags();
    stream.flags((flags & ~(ios_base::basefield | ios_base::uppercase)) |
                 ios_base::hex | ios_base::showbase);
    out = __put_integer(out, stream, fill,
                        reinterpret_cast<unsigned long>(value), "");
    stream.flags(flags);
    return out;
  }

private:
  static bool __has(ios_base &stream, ios_base::fmtflags flag) {
    return (stream.flags() & flag) != ios_base::fmtflags(0);
  }

  Out __put_signed(Out out, ios_base &stream, C fill, long long value) const {
    ios_base::fmtflags base = stream.flags() & ios_base::basefield;
    if (base == ios_base::oct || base == ios_base::hex) {
      return __put_integer(out, stream, fill, __to_unsigned(value), "");
    }
    unsigned long long magnitude = static_cast<unsigned long long>(value);
    if (value < 0) {
      return __put_integer(out, stream, fill, 0 - magnitude, "-");
    }
    return __put_integer(out, stream, fill, magnitude,
                         __has(stream, ios_base::showpos) ? "+" : "");
  }
  static unsigned long long __to_unsigned(long long value) {
    return static_cast<unsigned long long>(value);
  }

  static basic_string<C> __widen(const ctype<C> &kinds, const char *text) {
    basic_string<C> result;
    for (; *text != '\0'; ++text) {
      result.push_back(kinds.widen(*text));
    }
    return result;
  }

  Out __put_integer(Out out, ios_base &stream, C fill, unsigned long long value,
                    const char *sign) const {
    ios_base::fmtflags base = stream.flags() & ios_base::basefield;
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    bool upper = __has(stream, ios_base::uppercase);
    unsigned radix = base == ios_base::oct   ? 8
                     : base == ios_base::hex ? 16
                                             : 10;
    basic_string<C> prefix = __widen(kinds, sign);
    bool has_base = value != 0 && __has(stream, ios_base::showbase);
    if (has_base && radix == 16) {
      prefix = __widen(kinds, upper ? "0X" : "0x");
    }
    basic_string<C> reversed;
    do {
      unsigned digit = static_cast<unsigned>(value % radix);
      reversed.push_back(kinds.widen(static_cast<char>(
          digit < 10 ? '0' + digit : (upper ? 'A' : 'a') + (digit - 10))));
      value /= radix;
    } while (value != 0);
    basic_string<C> digits(reversed.rbegin(), reversed.rend());
    const numpunct<C> &marks = use_facet<numpunct<C>>(stream._M_getloc());
    digits =
        __cpp2rust_group<C>(digits, marks.thousands_sep(), marks.grouping());
    if (has_base && radix == 8) {
      digits.insert(digits.begin(), kinds.widen('0'));
    }
    return __cpp2rust_put<C>(out, stream, fill, prefix + digits, prefix.size());
  }

  template <class Float>
  Out __put_float(Out out, ios_base &stream, C fill, Float value,
                  const char *length) const {
    ios_base::fmtflags kind = stream.flags() & ios_base::floatfield;
    bool upper = __has(stream, ios_base::uppercase);
    bool is_hex = kind == ios_base::floatfield;
    string format = "%";
    if (__has(stream, ios_base::showpos)) {
      format += '+';
    }
    if (__has(stream, ios_base::showpoint)) {
      format += '#';
    }
    if (!is_hex) {
      format += ".*";
    }
    format += length;
    format += is_hex                         ? (upper ? 'A' : 'a')
              : kind == ios_base::fixed      ? (upper ? 'F' : 'f')
              : kind == ios_base::scientific ? (upper ? 'E' : 'e')
                                             : (upper ? 'G' : 'g');
    int precision = static_cast<int>(stream.precision());
    int size = is_hex ? snprintf(nullptr, 0, format.c_str(), value)
                      : snprintf(nullptr, 0, format.c_str(), precision, value);
    vector<char> text(static_cast<size_t>(size) + 1);
    if (is_hex) {
      snprintf(text.data(), text.size(), format.c_str(), value);
    } else {
      snprintf(text.data(), text.size(), format.c_str(), precision, value);
    }
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    size_t next = 0;
    size_t end = static_cast<size_t>(size);
    basic_string<C> result;
    if (text[0] == '-' || text[0] == '+') {
      result.push_back(kinds.widen(text[next]));
      ++next;
    }
    if (is_hex && end - next > 2 && text[next] == '0' &&
        (text[next + 1] == 'x' || text[next + 1] == 'X')) {
      result.push_back(kinds.widen(text[next]));
      result.push_back(kinds.widen(text[next + 1]));
      next += 2;
    }
    size_t prefix = result.size();
    const numpunct<C> &marks = use_facet<numpunct<C>>(stream._M_getloc());
    basic_string<C> digits;
    while (next < end && text[next] >= '0' && text[next] <= '9') {
      digits.push_back(kinds.widen(text[next]));
      ++next;
    }
    result += is_hex ? digits
                     : __cpp2rust_group<C>(digits, marks.thousands_sep(),
                                           marks.grouping());
    // That of the locale of the C library.
    if (next < end && !digits.empty() && text[next] != 'e' &&
        text[next] != 'E' && text[next] != 'p' && text[next] != 'P') {
      result.push_back(marks.decimal_point());
      ++next;
    }
    for (; next < end; ++next) {
      result.push_back(kinds.widen(text[next]));
    }
    return __cpp2rust_put<C>(out, stream, fill, result, prefix);
  }
};
template <class C, class Out>
locale::id num_put<C, Out>::id(locale::__category{locale::numeric});
template <class C>
struct __cpp2rust_standard_facet<num_put<C, ostreambuf_iterator<C>>> {
  static const num_put<C, ostreambuf_iterator<C>> *make(const locale &) {
    return new num_put<C, ostreambuf_iterator<C>>();
  }
};

// [locale.nm.get].
template <class C, class In> class num_get : public locale::facet {
public:
  typedef C char_type;
  typedef In iter_type;
  static locale::id id;

  explicit num_get(size_t references = 0) : locale::facet(references) {}

#define __CPP2RUST_GET(Type)                                                   \
  In get(In in, In end, ios_base &stream, ios_base::iostate &state,            \
         Type &value) const {                                                  \
    return do_get(in, end, stream, state, value);                              \
  }
  __CPP2RUST_GET(bool)
  __CPP2RUST_GET(long)
  __CPP2RUST_GET(long long)
  __CPP2RUST_GET(unsigned short)
  __CPP2RUST_GET(unsigned int)
  __CPP2RUST_GET(unsigned long)
  __CPP2RUST_GET(unsigned long long)
  __CPP2RUST_GET(float)
  __CPP2RUST_GET(double)
  __CPP2RUST_GET(long double)
  __CPP2RUST_GET(void *)
#undef __CPP2RUST_GET

protected:
  ~num_get() override {}
  virtual In do_get(In in, In end, ios_base &stream, ios_base::iostate &state,
                    bool &value) const {
    if ((stream.flags() & ios_base::boolalpha) == ios_base::fmtflags(0)) {
      long number = -1;
      in = do_get(in, end, stream, state, number);
      value = number != 0;
      if (number != 0 && number != 1) {
        state = ios_base::failbit | (state & ios_base::eofbit);
      }
      return in;
    }
    const numpunct<C> &marks = use_facet<numpunct<C>>(stream._M_getloc());
    basic_string<C> yes = marks.truename();
    basic_string<C> no = marks.falsename();
    // The names that start with the characters that were read.
    bool may_be_yes = true;
    bool may_be_no = true;
    bool at_end = false;
    size_t n = 0;
    while ((may_be_yes && n < yes.size()) || (may_be_no && n < no.size())) {
      if (in == end) {
        at_end = true;
        break;
      }
      C c = *in;
      bool next_yes = may_be_yes && n < yes.size() && yes[n] == c;
      bool next_no = may_be_no && n < no.size() && no[n] == c;
      if (!next_yes && !next_no) {
        break;
      }
      may_be_yes = next_yes;
      may_be_no = next_no;
      ++n;
      ++in;
    }
    bool is_yes = may_be_yes && n == yes.size() && n != 0;
    bool is_no = may_be_no && n == no.size() && n != 0;
    value = is_yes && !is_no;
    state = is_yes != is_no ? ios_base::goodbit : ios_base::failbit;
    if (at_end) {
      state |= ios_base::eofbit;
    }
    return in;
  }
#define __CPP2RUST_DO_GET(Type, Read)                                          \
  virtual In do_get(In in, In end, ios_base &stream, ios_base::iostate &state, \
                    Type &value) const {                                       \
    return Read(in, end, stream, state, value);                                \
  }
  __CPP2RUST_DO_GET(long, __get_integer)
  __CPP2RUST_DO_GET(long long, __get_integer)
  __CPP2RUST_DO_GET(unsigned short, __get_integer)
  __CPP2RUST_DO_GET(unsigned int, __get_integer)
  __CPP2RUST_DO_GET(unsigned long, __get_integer)
  __CPP2RUST_DO_GET(unsigned long long, __get_integer)
  __CPP2RUST_DO_GET(float, __get_float)
  __CPP2RUST_DO_GET(double, __get_float)
  __CPP2RUST_DO_GET(long double, __get_float)
#undef __CPP2RUST_DO_GET
  virtual In do_get(In in, In end, ios_base &stream, ios_base::iostate &state,
                    void *&value) const {
    ios_base::fmtflags flags = stream.flags();
    stream.flags((flags & ~ios_base::basefield) | ios_base::hex);
    unsigned long address = 0;
    in = __get_integer(in, end, stream, state, address);
    stream.flags(flags);
    value = reinterpret_cast<void *>(address);
    return in;
  }

private:
  static int __digit(C c) {
    if (c >= static_cast<C>('0') && c <= static_cast<C>('9')) {
      return static_cast<int>(c - static_cast<C>('0'));
    }
    if (c >= static_cast<C>('a') && c <= static_cast<C>('f')) {
      return static_cast<int>(c - static_cast<C>('a')) + 10;
    }
    if (c >= static_cast<C>('A') && c <= static_cast<C>('F')) {
      return static_cast<int>(c - static_cast<C>('A')) + 10;
    }
    return 99;
  }

  template <class Integer>
  In __get_integer(In in, In end, ios_base &stream, ios_base::iostate &state,
                   Integer &value) const {
    const numpunct<C> &marks = use_facet<numpunct<C>>(stream._M_getloc());
    string grouping = marks.grouping();
    bool has_groups = __cpp2rust_has_groups(grouping);
    C separator = marks.thousands_sep();
    C point = marks.decimal_point();
    ios_base::fmtflags basefield = stream.flags() & ios_base::basefield;
    int base = basefield == ios_base::oct           ? 8
               : basefield == ios_base::hex         ? 16
               : basefield == ios_base::fmtflags(0) ? 0
                                                    : 10;
    // A separator or a decimal point is nothing else.
    auto is_mark = [&](C c) {
      return (has_groups && c == separator) || c == point;
    };
    bool negative = false;
    if (in != end) {
      C c = *in;
      if ((c == static_cast<C>('-') || c == static_cast<C>('+')) &&
          !is_mark(c)) {
        negative = c == static_cast<C>('-');
        ++in;
      }
    }
    // The prefix, which isn't a part of the first group.
    bool any = false;
    int group = 0;
    if (in != end && *in == static_cast<C>('0') && base != 10 &&
        !is_mark(*in)) {
      any = true;
      ++in;
      if (in != end && base != 8 && !is_mark(*in) &&
          (*in == static_cast<C>('x') || *in == static_cast<C>('X'))) {
        any = false;
        base = 16;
        ++in;
      } else if (base == 0) {
        base = 8;
      } else if (base == 16) {
        group = 1;
      }
    }
    if (base == 0) {
      base = 10;
    }
    constexpr bool is_signed = numeric_limits<Integer>::is_signed;
    constexpr unsigned long long max =
        static_cast<unsigned long long>(numeric_limits<Integer>::max());
    unsigned long long limit = is_signed && negative ? max + 1 : max;
    unsigned long long number = 0;
    bool overflow = false;
    bool valid = true;
    vector<int> groups;
    for (; in != end; ++in) {
      C c = *in;
      if (has_groups && c == separator) {
        if (group == 0) {
          valid = false;
          break;
        }
        groups.push_back(group);
        group = 0;
        continue;
      }
      if (c == point) {
        break;
      }
      int digit = __digit(c);
      if (digit >= base) {
        break;
      }
      any = true;
      ++group;
      if (number > (limit - static_cast<unsigned long long>(digit)) /
                       static_cast<unsigned long long>(base)) {
        overflow = true;
      } else {
        number = number * static_cast<unsigned long long>(base) +
                 static_cast<unsigned long long>(digit);
      }
    }
    if (!groups.empty()) {
      groups.push_back(group);
      if (!__cpp2rust_check_groups(groups, grouping)) {
        state = ios_base::failbit;
      }
    }
    if (!any || !valid) {
      value = 0;
      state = ios_base::failbit;
    } else if (overflow) {
      value = is_signed && negative ? numeric_limits<Integer>::min()
                                    : numeric_limits<Integer>::max();
      state = ios_base::failbit;
    } else {
      value = static_cast<Integer>(negative ? 0 - number : number);
    }
    if (in == end) {
      state |= ios_base::eofbit;
    }
    return in;
  }

  static void __parse(const char *text, char **end, float &value) {
    value = strtof(text, end);
  }
  static void __parse(const char *text, char **end, double &value) {
    value = strtod(text, end);
  }
  static void __parse(const char *text, char **end, long double &value) {
    value = strtold(text, end);
  }

  template <class Float>
  In __get_float(In in, In end, ios_base &stream, ios_base::iostate &state,
                 Float &value) const {
    const numpunct<C> &marks = use_facet<numpunct<C>>(stream._M_getloc());
    string grouping = marks.grouping();
    bool has_groups = __cpp2rust_has_groups(grouping);
    C separator = marks.thousands_sep();
    C point = marks.decimal_point();
    string text;
    vector<int> groups;
    int group = 0;
    bool has_digits = false;
    bool has_point = false;
    bool has_exponent = false;
    bool valid = true;
    for (; in != end; ++in) {
      C c = *in;
      int digit = __digit(c);
      // A separator or a decimal point is nothing else.
      if (has_groups && c == separator) {
        if (has_point || has_exponent) {
          break;
        }
        if (group == 0) {
          valid = false;
          break;
        }
        groups.push_back(group);
        group = 0;
      } else if (c == point) {
        if (has_point || has_exponent) {
          break;
        }
        if (!groups.empty()) {
          groups.push_back(group);
        }
        text += '.';
        has_point = true;
      } else if (digit < 10) {
        text += static_cast<char>('0' + digit);
        has_digits = true;
        ++group;
      } else if (digit == 14 && has_digits && !has_exponent) {
        if (!groups.empty() && !has_point) {
          groups.push_back(group);
        }
        text += 'e';
        has_exponent = true;
      } else if ((c == static_cast<C>('+') || c == static_cast<C>('-')) &&
                 (text.empty() || text.back() == 'e')) {
        text += c == static_cast<C>('-') ? '-' : '+';
      } else {
        break;
      }
    }
    if (!groups.empty() && !has_point && !has_exponent) {
      groups.push_back(group);
    }
    value = 0;
    if (valid && has_digits) {
      __cpp2rust_c_locale guard(LC_NUMERIC, "C");
      char *rest = nullptr;
      __parse(text.c_str(), &rest, value);
      if (*rest != '\0') {
        value = 0;
        state = ios_base::failbit;
      } else if (value > numeric_limits<Float>::max()) {
        value = numeric_limits<Float>::max();
        state = ios_base::failbit;
      } else if (value < numeric_limits<Float>::lowest()) {
        value = numeric_limits<Float>::lowest();
        state = ios_base::failbit;
      }
      if (!groups.empty() && !__cpp2rust_check_groups(groups, grouping)) {
        state = ios_base::failbit;
      }
    } else {
      state = ios_base::failbit;
    }
    if (in == end) {
      state |= ios_base::eofbit;
    }
    return in;
  }
};
template <class C, class In>
locale::id num_get<C, In>::id(locale::__category{locale::numeric});
template <class C>
struct __cpp2rust_standard_facet<num_get<C, istreambuf_iterator<C>>> {
  static const num_get<C, istreambuf_iterator<C>> *make(const locale &) {
    return new num_get<C, istreambuf_iterator<C>>();
  }
};
} // namespace std

#endif
