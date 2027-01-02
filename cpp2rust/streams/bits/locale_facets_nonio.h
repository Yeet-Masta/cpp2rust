// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [category.time], [category.monetary] and [category.messages].
#ifndef _LOCALE_FACETS_NONIO_H
#define _LOCALE_FACETS_NONIO_H 1

#include <bits/cpp2rust_time_fields.h>
#include <bits/locale_facets.h>
#include <ctime>
#include <cwchar>

// Not a system header, even if one includes it.
# 16 "bits/locale_facets_nonio.h"
namespace std {
class time_base {
public:
  enum dateorder { no_order, dmy, mdy, ymd, ydm };
};

// The names and formats of a locale.
template <class C> struct __cpp2rust_time_names {
  typedef basic_string<C> string_type;
  string_type days[7];
  string_type short_days[7];
  string_type months[12];
  string_type short_months[12];
  string_type halves[2];
  string_type date_time;
  string_type date;
  string_type time;
  string_type half_time;

  explicit __cpp2rust_time_names(const string &name) {
    __cpp2rust_c_locale characters(LC_CTYPE, name);
    __cpp2rust_c_locale guard(LC_TIME, name);
    for (int i = 0; i < 7; ++i) {
      get(DAY_1 + i, days[i]);
      get(ABDAY_1 + i, short_days[i]);
    }
    for (int i = 0; i < 12; ++i) {
      get(MON_1 + i, months[i]);
      get(ABMON_1 + i, short_months[i]);
    }
    get(AM_STR, halves[0]);
    get(PM_STR, halves[1]);
    get(D_T_FMT, date_time);
    get(D_FMT, date);
    get(T_FMT, time);
    get(T_FMT_AMPM, half_time);
  }

private:
  static void get(int item, string_type &text) {
    __cpp2rust_from_locale(nl_langinfo(item), text);
  }
};

_GLIBCXX_BEGIN_NAMESPACE_CXX11
template <class C, class In>
class time_get : public locale::facet, public time_base {
public:
  typedef C char_type;
  typedef In iter_type;
  static locale::id id;

  explicit time_get(size_t references = 0)
      : locale::facet(references), names_("C") {}

  dateorder date_order() const { return do_date_order(); }
#define __CPP2RUST_GET(Name)                                                   \
  In get_##Name(In in, In end, ios_base &stream, ios_base::iostate &state,     \
                tm *time) const {                                              \
    return do_get_##Name(in, end, stream, state, time);                        \
  }
  __CPP2RUST_GET(time)
  __CPP2RUST_GET(date)
  __CPP2RUST_GET(weekday)
  __CPP2RUST_GET(monthname)
  __CPP2RUST_GET(year)
#undef __CPP2RUST_GET
  In get(In in, In end, ios_base &stream, ios_base::iostate &state, tm *time,
         char format, char modifier = 0) const {
    return do_get(in, end, stream, state, time, format, modifier);
  }
  In get(In in, In end, ios_base &stream, ios_base::iostate &state, tm *time,
         const C *format, const C *format_end) const {
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    __cpp2rust_time_fields fields;
    state = ios_base::goodbit;
    while (format != format_end && state == ios_base::goodbit) {
      if (in == end) {
        // Spaces may stand for nothing.
        if (!kinds.is(ctype_base::space, *format)) {
          state = ios_base::eofbit | ios_base::failbit;
          break;
        }
        ++format;
      } else if (kinds.narrow(*format, 0) == '%') {
        ++format;
        if (format == format_end) {
          state = ios_base::failbit;
          break;
        }
        char kind = kinds.narrow(*format, 0);
        char modifier = 0;
        ++format;
        if (kind == 'E' || kind == 'O') {
          if (format == format_end) {
            state = ios_base::failbit;
            break;
          }
          modifier = kind;
          kind = kinds.narrow(*format, 0);
          ++format;
        }
        if (kind == 'U' || kind == 'W') {
          int digits = 0;
          in = __get_number(in, end, stream, state, 0, 53, 2, fields.week,
                            digits);
          if (in == end) {
            state |= ios_base::eofbit;
          }
        } else {
          in = get(in, end, stream, state, time, kind, modifier);
        }
        if ((state & ios_base::failbit) == ios_base::goodbit) {
          fields.__add(kind, *time);
        }
      } else if (kinds.is(ctype_base::space, *format)) {
        ++format;
        while (in != end && kinds.is(ctype_base::space, *in)) {
          ++in;
        }
      } else if (kinds.tolower(*in) == kinds.tolower(*format)) {
        ++in;
        ++format;
      } else {
        state = ios_base::failbit;
      }
    }
    if ((state & ios_base::failbit) == ios_base::goodbit) {
      fields.__complete(*time);
    }
    return in;
  }

protected:
  time_get(const string &name, size_t references)
      : locale::facet(references), names_(name) {}
  ~time_get() override {}

  virtual dateorder do_date_order() const { return no_order; }
  virtual In do_get_time(In in, In end, ios_base &stream,
                         ios_base::iostate &state, tm *time) const {
    return __get(in, end, stream, state, time, names_.time);
  }
  virtual In do_get_date(In in, In end, ios_base &stream,
                         ios_base::iostate &state, tm *time) const {
    return __get(in, end, stream, state, time, names_.date);
  }
  virtual In do_get_weekday(In in, In end, ios_base &stream,
                            ios_base::iostate &state, tm *time) const {
    int value = 0;
    in = __get_name(in, end, stream, state, names_.days, names_.short_days, 7,
                    value);
    return __store(in, end, state, time->tm_wday, value);
  }
  virtual In do_get_monthname(In in, In end, ios_base &stream,
                              ios_base::iostate &state, tm *time) const {
    int value = 0;
    in = __get_name(in, end, stream, state, names_.months, names_.short_months,
                    12, value);
    return __store(in, end, state, time->tm_mon, value);
  }
  virtual In do_get_year(In in, In end, ios_base &stream,
                         ios_base::iostate &state, tm *time) const {
    int value = 0;
    int digits = 0;
    in = __get_number(in, end, stream, state, 0, 9999, 4, value, digits);
    if (digits <= 2) {
      value += value < 69 ? 2000 : 1900;
    }
    return __store(in, end, state, time->tm_year, value - 1900);
  }

  virtual In do_get(In in, In end, ios_base &stream, ios_base::iostate &state,
                    tm *time, char format, char) const {
    int value = 0;
    int digits = 0;
    state = ios_base::goodbit;
    ios_base::iostate read = ios_base::goodbit;
    switch (format) {
    case 'a':
    case 'A':
      in = __get_name(in, end, stream, read, names_.days, names_.short_days, 7,
                      value);
      __store(read, time->tm_wday, value);
      break;
    case 'b':
    case 'B':
    case 'h':
      in = __get_name(in, end, stream, read, names_.months, names_.short_months,
                      12, value);
      __store(read, time->tm_mon, value);
      break;
    case 'c':
      in = __get(in, end, stream, read, time, names_.date_time);
      break;
    case 'C':
      in = __get_number(in, end, stream, read, 0, 99, 2, value, digits);
      __store(read, time->tm_year, value * 100 - 1900);
      break;
    case 'd':
    case 'e':
      if (in != end && __is_space(stream, *in)) {
        ++in;
      }
      in = __get_number(in, end, stream, read, 1, 31, 2, value, digits);
      __store(read, time->tm_mday, value);
      break;
    case 'D':
      in = __get(in, end, stream, read, time, "%m/%d/%y");
      break;
    case 'F':
      in = __get(in, end, stream, read, time, "%Y-%m-%d");
      break;
    case 'H':
    case 'k':
      in = __get_number(in, end, stream, read, 0, 23, 2, value, digits);
      __store(read, time->tm_hour, value);
      break;
    case 'I':
    case 'l':
      in = __get_number(in, end, stream, read, 1, 12, 2, value, digits);
      // That of the afternoon if it was read before.
      __store(read, time->tm_hour, value % 12);
      break;
    case 'j':
      in = __get_number(in, end, stream, read, 1, 366, 3, value, digits);
      __store(read, time->tm_yday, value - 1);
      break;
    case 'm':
      in = __get_number(in, end, stream, read, 1, 12, 2, value, digits);
      __store(read, time->tm_mon, value - 1);
      break;
    case 'M':
      in = __get_number(in, end, stream, read, 0, 59, 2, value, digits);
      __store(read, time->tm_min, value);
      break;
    case 'n':
    case 't':
      while (in != end && __is_space(stream, *in)) {
        ++in;
      }
      break;
    case 'p':
      in = __get_name(in, end, stream, read, names_.halves, names_.halves, 2,
                      value);
      if (read == ios_base::goodbit) {
        time->tm_hour = time->tm_hour % 12 + 12 * value;
      }
      break;
    case 'r':
      in = __get(in, end, stream, read, time, names_.half_time);
      break;
    case 'R':
      in = __get(in, end, stream, read, time, "%H:%M");
      break;
    case 'S':
      in = __get_number(in, end, stream, read, 0, 60, 2, value, digits);
      __store(read, time->tm_sec, value);
      break;
    case 'T':
      in = __get(in, end, stream, read, time, "%H:%M:%S");
      break;
    case 'u':
    case 'w':
      in = __get_number(in, end, stream, read, format == 'u' ? 1 : 0,
                        format == 'u' ? 7 : 6, 1, value, digits);
      __store(read, time->tm_wday, value % 7);
      break;
    case 'U':
    case 'V':
    case 'W':
      in = __get_number(in, end, stream, read, 0, 53, 2, value, digits);
      break;
    case 'x':
      in = __get(in, end, stream, read, time, names_.date);
      break;
    case 'X':
      in = __get(in, end, stream, read, time, names_.time);
      break;
    case 'y':
      in = __get_number(in, end, stream, read, 0, 99, 2, value, digits);
      value = value < 69 ? value + 2000 : value + 1900;
      // As an extension, like in libstdc++, a year of up to four digits.
      for (int size = digits; size >= 2 && size < 4 && in != end; ++size) {
        char c = use_facet<ctype<C>>(stream._M_getloc()).narrow(*in, '*');
        if (c < '0' || c > '9') {
          break;
        }
        value = (size == 2 ? value % 100 : value) * 10 + (c - '0');
        ++in;
      }
      __store(read, time->tm_year, value - 1900);
      break;
    case 'Y':
      in = __get_number(in, end, stream, read, 0, 9999, 4, value, digits);
      __store(read, time->tm_year, value - 1900);
      break;
    case '%':
      if (in != end && *in == static_cast<C>('%')) {
        ++in;
      } else {
        read = ios_base::failbit;
      }
      break;
    default:
      read = ios_base::failbit;
    }
    state |= read;
    if (in == end) {
      state |= ios_base::eofbit;
    }
    return in;
  }

private:
  static bool __is_space(ios_base &stream, C c) {
    return use_facet<ctype<C>>(stream._M_getloc()).is(ctype_base::space, c);
  }
  static void __store(ios_base::iostate state, int &to, int value) {
    if ((state & ios_base::failbit) == ios_base::goodbit) {
      to = value;
    }
  }
  static In __store(In in, In end, ios_base::iostate &state, int &to,
                    int value) {
    __store(state, to, value);
    if (in == end) {
      state |= ios_base::eofbit;
    }
    return in;
  }
  In __get(In in, In end, ios_base &stream, ios_base::iostate &state, tm *time,
           const basic_string<C> &format) const {
    ios_base::iostate read = ios_base::goodbit;
    in = get(in, end, stream, read, time, format.data(),
             format.data() + format.size());
    state |= read;
    // The end is only one of the input if there was more to read.
    if (in == end) {
      state |= ios_base::eofbit;
    }
    return in;
  }
  In __get(In in, In end, ios_base &stream, ios_base::iostate &state, tm *time,
           const char *format) const {
    return __get(in, end, stream, state, time, __cpp2rust_widen<C>(format));
  }
  static In __get_number(In in, In end, ios_base &stream,
                         ios_base::iostate &state, int min, int max, int size,
                         int &value, int &digits) {
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    int number = 0;
    digits = 0;
    while (in != end && digits < size) {
      char c = kinds.narrow(*in, '*');
      if (c < '0' || c > '9') {
        break;
      }
      if (number * 10 + (c - '0') > max) {
        state |= ios_base::failbit;
        return in;
      }
      number = number * 10 + (c - '0');
      ++digits;
      ++in;
    }
    if (digits == 0 || number < min) {
      state |= ios_base::failbit;
    } else {
      value = number;
    }
    return in;
  }
  // The longest of the names.
  static In __get_name(In in, In end, ios_base &stream,
                       ios_base::iostate &state, const basic_string<C> *names,
                       const basic_string<C> *short_names, int count,
                       int &value) {
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    vector<bool> matches(static_cast<size_t>(2 * count), true);
    int found = -1;
    size_t n = 0;
    while (true) {
      found = -1;
      bool any = false;
      for (int i = 0; i < 2 * count; ++i) {
        const basic_string<C> &name =
            i < count ? names[i] : short_names[i - count];
        if (!matches[static_cast<size_t>(i)]) {
          continue;
        }
        if (name.size() == n) {
          found = n != 0 ? i % count : found;
        } else if (in != end && kinds.tolower(name[n]) == kinds.tolower(*in)) {
          any = true;
          continue;
        }
        matches[static_cast<size_t>(i)] = false;
      }
      if (!any) {
        break;
      }
      ++in;
      ++n;
    }
    if (found < 0) {
      state |= ios_base::failbit;
    } else {
      value = found;
    }
    return in;
  }

  __cpp2rust_time_names<C> names_;
};
template <class C, class In>
locale::id time_get<C, In>::id(locale::__category{locale::time});

template <class C, class In> class time_get_byname : public time_get<C, In> {
public:
  explicit time_get_byname(const char *name, size_t references = 0)
      : time_get<C, In>(string(name), references) {}
  explicit time_get_byname(const string &name, size_t references = 0)
      : time_get<C, In>(name, references) {}

protected:
  ~time_get_byname() override {}
};
_GLIBCXX_END_NAMESPACE_CXX11
template <class C, class In> struct __cpp2rust_facet_by_name<time_get<C, In>> {
  typedef time_get_byname<C, In> type;
};
__CPP2RUST_FACET(time, time_get<char>)
__CPP2RUST_FACET(time, time_get<wchar_t>)

template <class C, class Out> class time_put : public locale::facet {
public:
  typedef C char_type;
  typedef Out iter_type;
  static locale::id id;

  explicit time_put(size_t references = 0)
      : locale::facet(references), name_("C") {}

  Out put(Out out, ios_base &stream, C fill, const tm *time, const C *begin,
          const C *end) const {
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    for (; begin != end; ++begin) {
      if (kinds.narrow(*begin, 0) != '%') {
        *out = *begin;
        ++out;
        continue;
      }
      ++begin;
      if (begin == end) {
        break;
      }
      char format = kinds.narrow(*begin, 0);
      char modifier = 0;
      if (format == 'E' || format == 'O') {
        ++begin;
        if (begin == end) {
          break;
        }
        modifier = format;
        format = kinds.narrow(*begin, 0);
      }
      out = do_put(out, stream, fill, time, format, modifier);
    }
    return out;
  }
  Out put(Out out, ios_base &stream, C fill, const tm *time, char format,
          char modifier = 0) const {
    return do_put(out, stream, fill, time, format, modifier);
  }

protected:
  time_put(const string &name, size_t references)
      : locale::facet(references), name_(name) {}
  ~time_put() override {}
  virtual Out do_put(Out out, ios_base &, C, const tm *time, char format,
                     char modifier) const {
    // A space follows, as an empty result can't be told from an error.
    string text = "%";
    if (modifier != 0) {
      text += modifier;
    }
    text += format;
    text += ' ';
    __cpp2rust_c_locale characters(LC_CTYPE, name_);
    __cpp2rust_c_locale guard(LC_TIME, name_);
    char result[256];
    size_t size = strftime(&result[0], 256, text.c_str(), time);
    basic_string<C> chars;
    __cpp2rust_from_locale(&result[0], chars);
    for (size_t i = 0; size != 0 && i + 1 < chars.size(); ++i) {
      *out = chars[i];
      ++out;
    }
    return out;
  }

private:
  string name_;
};
template <class C, class Out>
locale::id time_put<C, Out>::id(locale::__category{locale::time});

template <class C, class Out> class time_put_byname : public time_put<C, Out> {
public:
  explicit time_put_byname(const char *name, size_t references = 0)
      : time_put<C, Out>(string(name), references) {}
  explicit time_put_byname(const string &name, size_t references = 0)
      : time_put<C, Out>(name, references) {}

protected:
  ~time_put_byname() override {}
};
template <class C, class Out>
struct __cpp2rust_facet_by_name<time_put<C, Out>> {
  typedef time_put_byname<C, Out> type;
};
__CPP2RUST_FACET(time, time_put<char>)
__CPP2RUST_FACET(time, time_put<wchar_t>)

class money_base {
public:
  enum part { none, space, symbol, sign, value };
  struct pattern {
    char field[4];
  };

  // Of the values that the C library has for a sign.
  static pattern __make(char precedes, char separated, char position) {
    pattern result = {{symbol, sign, none, value}};
    if (position < 0 || position > 4) {
      return result;
    }
    bool before = precedes != 0;
    part first = before ? symbol : value;
    part second = before ? value : symbol;
    part gap = separated != 0 ? space : none;
    if (position <= 1) {
      result = {{sign, char(first), char(gap), char(second)}};
    } else if (position == 2) {
      result = {{char(first), char(gap), char(second), sign}};
    } else if (position == 3) {
      result = before ? pattern{{sign, symbol, char(gap), value}}
                      : pattern{{value, char(gap), sign, symbol}};
    } else {
      result = before ? pattern{{symbol, sign, char(gap), value}}
                      : pattern{{value, char(gap), symbol, sign}};
    }
    // Nothing that stands for no characters is the last.
    if (separated == 0 && position == 2) {
      result = {{char(first), none, char(second), sign}};
    }
    return result;
  }
};

_GLIBCXX_BEGIN_NAMESPACE_CXX11
template <class C, bool Intl>
class moneypunct : public locale::facet, public money_base {
public:
  typedef C char_type;
  typedef basic_string<C> string_type;
  static constexpr bool intl = Intl;
  static locale::id id;

  explicit moneypunct(size_t references = 0)
      : locale::facet(references), point_('.'), separator_(','), digits_(0),
        positive_format_(__default()), negative_format_(__default()) {}

  C decimal_point() const { return do_decimal_point(); }
  C thousands_sep() const { return do_thousands_sep(); }
  string grouping() const { return do_grouping(); }
  string_type curr_symbol() const { return do_curr_symbol(); }
  string_type positive_sign() const { return do_positive_sign(); }
  string_type negative_sign() const { return do_negative_sign(); }
  int frac_digits() const { return do_frac_digits(); }
  pattern pos_format() const { return do_pos_format(); }
  pattern neg_format() const { return do_neg_format(); }

protected:
  ~moneypunct() override {}
  virtual C do_decimal_point() const { return point_; }
  virtual C do_thousands_sep() const { return separator_; }
  virtual string do_grouping() const { return grouping_; }
  virtual string_type do_curr_symbol() const { return symbol_; }
  virtual string_type do_positive_sign() const { return positive_; }
  virtual string_type do_negative_sign() const { return negative_; }
  virtual int do_frac_digits() const { return digits_; }
  virtual pattern do_pos_format() const { return positive_format_; }
  virtual pattern do_neg_format() const { return negative_format_; }

  static pattern __default() {
    pattern result = {{symbol, sign, none, value}};
    return result;
  }

  C point_;
  C separator_;
  string grouping_;
  string_type symbol_;
  string_type positive_;
  string_type negative_;
  int digits_;
  pattern positive_format_;
  pattern negative_format_;
};
template <class C, bool Intl>
locale::id moneypunct<C, Intl>::id(locale::__category{locale::monetary});

template <class C, bool Intl>
class moneypunct_byname : public moneypunct<C, Intl> {
public:
  explicit moneypunct_byname(const char *name, size_t references = 0)
      : moneypunct_byname(string(name), references) {}
  explicit moneypunct_byname(const string &name, size_t references = 0)
      : moneypunct<C, Intl>(references) {
    if (__cpp2rust_is_classic(name)) {
      return;
    }
    __cpp2rust_c_locale characters(LC_CTYPE, name);
    __cpp2rust_c_locale guard(LC_MONETARY, name);
    this->point_ =
        __cpp2rust_character<C>(nl_langinfo(__MON_DECIMAL_POINT), '.');
    this->digits_ = __number(Intl ? __INT_FRAC_DIGITS : __FRAC_DIGITS, 0);
    const char *separator = nl_langinfo(__MON_THOUSANDS_SEP);
    if (*separator != '\0') {
      this->separator_ = __cpp2rust_character<C>(separator, ',');
      this->grouping_ = __cpp2rust_grouping(nl_langinfo(__MON_GROUPING));
    }
    __cpp2rust_from_locale(
        nl_langinfo(Intl ? __INT_CURR_SYMBOL : __CURRENCY_SYMBOL),
        this->symbol_);
    __cpp2rust_from_locale(nl_langinfo(__POSITIVE_SIGN), this->positive_);
    int position = __number(Intl ? __INT_N_SIGN_POSN : __N_SIGN_POSN, -1);
    if (position == 0) {
      this->negative_ = __cpp2rust_widen<C>("()");
    } else {
      __cpp2rust_from_locale(nl_langinfo(__NEGATIVE_SIGN), this->negative_);
    }
    this->positive_format_ = this->__make(
        char(__number(Intl ? __INT_P_CS_PRECEDES : __P_CS_PRECEDES, 0)),
        char(__number(Intl ? __INT_P_SEP_BY_SPACE : __P_SEP_BY_SPACE, 0)),
        char(__number(Intl ? __INT_P_SIGN_POSN : __P_SIGN_POSN, -1)));
    this->negative_format_ = this->__make(
        char(__number(Intl ? __INT_N_CS_PRECEDES : __N_CS_PRECEDES, 0)),
        char(__number(Intl ? __INT_N_SEP_BY_SPACE : __N_SEP_BY_SPACE, 0)),
        char(position));
  }

protected:
  ~moneypunct_byname() override {}

private:
  // CHAR_MAX is none.
  static int __number(int item, int other) {
    char number = *nl_langinfo(item);
    return number == CHAR_MAX ? other : number;
  }
};
_GLIBCXX_END_NAMESPACE_CXX11
template <class C, bool Intl>
struct __cpp2rust_facet_by_name<moneypunct<C, Intl>> {
  typedef moneypunct_byname<C, Intl> type;
};
__CPP2RUST_FACET(monetary, moneypunct<char, false>)
__CPP2RUST_FACET(monetary, moneypunct<char, true>)
__CPP2RUST_FACET(monetary, moneypunct<wchar_t, false>)
__CPP2RUST_FACET(monetary, moneypunct<wchar_t, true>)

_GLIBCXX_BEGIN_NAMESPACE_LDBL_OR_CXX11
template <class C, class Out> class money_put : public locale::facet {
public:
  typedef C char_type;
  typedef Out iter_type;
  typedef basic_string<C> string_type;
  static locale::id id;

  explicit money_put(size_t references = 0) : locale::facet(references) {}

  Out put(Out out, bool intl, ios_base &stream, C fill,
          long double units) const {
    return do_put(out, intl, stream, fill, units);
  }
  Out put(Out out, bool intl, ios_base &stream, C fill,
          const string_type &digits) const {
    return do_put(out, intl, stream, fill, digits);
  }

protected:
  ~money_put() override {}
  virtual Out do_put(Out out, bool intl, ios_base &stream, C fill,
                     long double units) const {
    int size = snprintf(nullptr, 0, "%.*Lf", 0, units);
    vector<char> text(static_cast<size_t>(size) + 1);
    snprintf(text.data(), text.size(), "%.*Lf", 0, units);
    return do_put(out, intl, stream, fill, __cpp2rust_widen<C>(text.data()));
  }
  virtual Out do_put(Out out, bool intl, ios_base &stream, C fill,
                     const string_type &digits) const {
    return intl ? __put<true>(out, stream, fill, digits)
                : __put<false>(out, stream, fill, digits);
  }

private:
  template <bool Intl>
  Out __put(Out out, ios_base &stream, C fill, const string_type &text) const {
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    const moneypunct<C, Intl> &marks =
        use_facet<moneypunct<C, Intl>>(stream._M_getloc());
    size_t begin = 0;
    string_type sign = marks.positive_sign();
    money_base::pattern pattern = marks.pos_format();
    if (!text.empty() && text[0] == kinds.widen('-')) {
      sign = marks.negative_sign();
      pattern = marks.neg_format();
      begin = 1;
    }
    size_t end = begin;
    while (end < text.size() && kinds.is(ctype_base::digit, text[end])) {
      ++end;
    }
    streamsize width = stream.width();
    if (end != begin) {
      size_t size = end - begin;
      size_t fraction = marks.frac_digits() > 0
                            ? static_cast<size_t>(marks.frac_digits())
                            : 0;
      string_type value;
      if (size > fraction) {
        value = __cpp2rust_group<C>(text.substr(begin, size - fraction),
                                    marks.thousands_sep(), marks.grouping());
      }
      if (fraction > 0) {
        value.push_back(marks.decimal_point());
        for (size_t i = size; i < fraction; ++i) {
          value.push_back(kinds.widen('0'));
        }
        value += text.substr(size > fraction ? end - fraction : begin,
                             size > fraction ? fraction : size);
      }
      bool shows =
          (stream.flags() & ios_base::showbase) != ios_base::fmtflags(0);
      string_type symbol = shows ? marks.curr_symbol() : string_type();
      ios_base::fmtflags adjust = stream.flags() & ios_base::adjustfield;
      size_t length = value.size() + sign.size() + symbol.size();
      bool pads = adjust == ios_base::internal &&
                  static_cast<streamsize>(length) < width;
      size_t padding = pads ? static_cast<size_t>(width) - length : 0;
      string_type result;
      for (int i = 0; i < 4; ++i) {
        switch (static_cast<money_base::part>(pattern.field[i])) {
        case money_base::symbol:
          result += symbol;
          break;
        case money_base::sign:
          if (!sign.empty()) {
            result.push_back(sign[0]);
          }
          break;
        case money_base::value:
          result += value;
          break;
        case money_base::space:
          result.append(pads ? padding : 1, fill);
          break;
        case money_base::none:
          result.append(padding, fill);
          break;
        }
      }
      if (sign.size() > 1) {
        result += sign.substr(1);
      }
      if (static_cast<streamsize>(result.size()) < width) {
        string_type spaces(static_cast<size_t>(width) - result.size(), fill);
        result = adjust == ios_base::left ? result + spaces : spaces + result;
      }
      for (C c : result) {
        *out = c;
        ++out;
      }
    }
    stream.width(0);
    return out;
  }
};
template <class C, class Out>
locale::id money_put<C, Out>::id(locale::__category{locale::monetary});

template <class C, class In> class money_get : public locale::facet {
public:
  typedef C char_type;
  typedef In iter_type;
  typedef basic_string<C> string_type;
  static locale::id id;

  explicit money_get(size_t references = 0) : locale::facet(references) {}

  In get(In in, In end, bool intl, ios_base &stream, ios_base::iostate &state,
         long double &units) const {
    return do_get(in, end, intl, stream, state, units);
  }
  In get(In in, In end, bool intl, ios_base &stream, ios_base::iostate &state,
         string_type &digits) const {
    return do_get(in, end, intl, stream, state, digits);
  }

protected:
  ~money_get() override {}
  virtual In do_get(In in, In end, bool intl, ios_base &stream,
                    ios_base::iostate &state, long double &units) const {
    string text;
    in = intl ? __get<true>(in, end, stream, state, text)
              : __get<false>(in, end, stream, state, text);
    if (!text.empty()) {
      units = strtold(text.c_str(), nullptr);
    }
    return in;
  }
  virtual In do_get(In in, In end, bool intl, ios_base &stream,
                    ios_base::iostate &state, string_type &digits) const {
    string text;
    in = intl ? __get<true>(in, end, stream, state, text)
              : __get<false>(in, end, stream, state, text);
    if (!text.empty()) {
      digits = __cpp2rust_widen<C>(text.c_str());
    }
    return in;
  }

private:
  // Reads the digits, after a minus sign if the value is negative.
  template <bool Intl>
  In __get(In in, In end, ios_base &stream, ios_base::iostate &state,
           string &units) const {
    const ctype<C> &kinds = use_facet<ctype<C>>(stream._M_getloc());
    const moneypunct<C, Intl> &marks =
        use_facet<moneypunct<C, Intl>>(stream._M_getloc());
    money_base::pattern pattern = marks.neg_format();
    string_type positive = marks.positive_sign();
    string_type negative = marks.negative_sign();
    string_type symbol = marks.curr_symbol();
    string grouping = marks.grouping();
    bool has_groups = __cpp2rust_has_groups(grouping);
    size_t fraction =
        marks.frac_digits() > 0 ? static_cast<size_t>(marks.frac_digits()) : 0;
    bool needs_symbol =
        (stream.flags() & ios_base::showbase) != ios_base::fmtflags(0);
    bool needs_sign = !positive.empty() && !negative.empty();
    string_type sign;
    bool is_negative = false;
    bool good = true;
    string digits;
    vector<int> groups;
    int group = 0;
    size_t decimals = 0;
    bool has_point = false;

    for (int i = 0; i < 4 && good; ++i) {
      switch (static_cast<money_base::part>(pattern.field[i])) {
      case money_base::symbol: {
        // An optional symbol is only read if something follows it.
        bool more =
            sign.size() > 1 || i == 0 ||
            (i == 1 && (needs_sign || pattern.field[0] == money_base::sign ||
                        pattern.field[2] == money_base::space)) ||
            (i == 2 && (pattern.field[3] == money_base::value ||
                        (needs_sign && pattern.field[3] == money_base::sign)));
        if (needs_symbol || more) {
          size_t n = 0;
          while (in != end && n < symbol.size() && *in == symbol[n]) {
            ++in;
            ++n;
          }
          if (n != symbol.size() && (n != 0 || needs_symbol)) {
            good = false;
          }
        }
        break;
      }
      case money_base::sign:
        if (!positive.empty() && in != end && *in == positive[0]) {
          sign = positive;
          ++in;
        } else if (!negative.empty() && in != end && *in == negative[0]) {
          is_negative = true;
          sign = negative;
          ++in;
        } else if (!positive.empty() && negative.empty()) {
          is_negative = true;
        } else if (needs_sign) {
          good = false;
        }
        break;
      case money_base::value:
        for (; in != end; ++in) {
          char c = kinds.narrow(*in, '*');
          if (c >= '0' && c <= '9') {
            digits += c;
            ++group;
            decimals += has_point ? 1 : 0;
          } else if (*in == marks.decimal_point() && !has_point &&
                     fraction > 0) {
            has_point = true;
          } else if (has_groups && *in == marks.thousands_sep() && !has_point) {
            if (group == 0) {
              good = false;
              break;
            }
            groups.push_back(group);
            group = 0;
            continue;
          } else {
            break;
          }
          if (has_point && !groups.empty() && decimals == 0) {
            groups.push_back(group);
            group = 0;
          }
        }
        if (!has_point && !groups.empty()) {
          groups.push_back(group);
        }
        good = good && !digits.empty();
        break;
      case money_base::space:
        if (in != end && kinds.is(ctype_base::space, *in)) {
          ++in;
        } else {
          good = false;
        }
        // Fallthrough.
      case money_base::none:
        if (i != 3) {
          while (in != end && kinds.is(ctype_base::space, *in)) {
            ++in;
          }
        }
        break;
      }
    }
    for (size_t i = 1; i < sign.size() && good; ++i) {
      if (in != end && *in == sign[i]) {
        ++in;
      } else {
        good = false;
      }
    }
    if (good) {
      size_t zeros = digits.find_first_not_of('0');
      digits = zeros == string::npos ? "0" : digits.substr(zeros);
      if (is_negative && digits[0] != '0') {
        digits.insert(digits.begin(), '-');
      }
      if (!groups.empty() && !__cpp2rust_check_groups(groups, grouping)) {
        state |= ios_base::failbit;
      }
      if (has_point && decimals != fraction) {
        good = false;
      }
    }
    if (good) {
      units = digits;
    } else {
      state |= ios_base::failbit;
    }
    if (in == end) {
      state |= ios_base::eofbit;
    }
    return in;
  }
};
template <class C, class In>
locale::id money_get<C, In>::id(locale::__category{locale::monetary});
_GLIBCXX_END_NAMESPACE_LDBL_OR_CXX11

#define __CPP2RUST_UNNAMED_FACET(...)                                          \
  template <> struct __cpp2rust_standard_facet<__VA_ARGS__> {                  \
    static const __VA_ARGS__ *make(const locale &) {                           \
      return new __VA_ARGS__();                                                \
    }                                                                          \
  };
__CPP2RUST_UNNAMED_FACET(money_put<char>)
__CPP2RUST_UNNAMED_FACET(money_put<wchar_t>)
__CPP2RUST_UNNAMED_FACET(money_get<char>)
__CPP2RUST_UNNAMED_FACET(money_get<wchar_t>)

// Without catalogs.
struct messages_base {
  typedef int catalog;
};
_GLIBCXX_BEGIN_NAMESPACE_CXX11
template <class C> class messages : public locale::facet, public messages_base {
public:
  typedef C char_type;
  typedef basic_string<C> string_type;
  static locale::id id;

  explicit messages(size_t references = 0) : locale::facet(references) {}

  catalog open(const string &name, const locale &loc) const {
    return do_open(name, loc);
  }
  string_type get(catalog messages, int set, int message,
                  const string_type &other) const {
    return do_get(messages, set, message, other);
  }
  void close(catalog messages) const { do_close(messages); }

protected:
  ~messages() override {}
  virtual catalog do_open(const string &, const locale &) const { return 0; }
  virtual string_type do_get(catalog, int, int,
                             const string_type &other) const {
    return other;
  }
  virtual void do_close(catalog) const {}
};
template <class C>
locale::id messages<C>::id(locale::__category{locale::messages});
template <class C> class messages_byname : public messages<C> {
public:
  explicit messages_byname(const char *, size_t references = 0)
      : messages<C>(references) {}
  explicit messages_byname(const string &, size_t references = 0)
      : messages<C>(references) {}

protected:
  ~messages_byname() override {}
};
_GLIBCXX_END_NAMESPACE_CXX11
__CPP2RUST_UNNAMED_FACET(messages<char>)
__CPP2RUST_UNNAMED_FACET(messages<wchar_t>)
#undef __CPP2RUST_UNNAMED_FACET
} // namespace std

#endif
