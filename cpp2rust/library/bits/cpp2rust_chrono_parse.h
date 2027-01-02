// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [time.parse]. The parts of a date or a time are read first, whatever its
// type, which is then made of them.
#ifndef CPP2RUST_LIBRARY_CHRONO_PARSE
#define CPP2RUST_LIBRARY_CHRONO_PARSE

#include <bits/chrono_io.h>
#include <chrono>
#include <istream>

// Not a system header, even if one includes it.
# 16 "bits/cpp2rust_chrono_parse.h"
namespace std {
namespace chrono {
// The parts that were read, which are -1 until then where that is no value.
struct __parsed {
  static constexpr int none = -100000;
  int year = none;
  int century = none;
  int year_of_century = none;
  int week_year = none;
  int week_year_of_century = none;
  int month = none;
  int day = none;
  int weekday = none;
  int day_of_year = none;
  int week_from_sunday = none;
  int week_from_monday = none;
  int week = none;
  int hour = none;
  int hour_of_half = none;
  int half = none;
  int minute = none;
  int second = none;
  int64_t fraction = 0;
  int64_t days = none;
  int offset = none;
  bool is_negative = false;

  bool has_time() const {
    return hour != none || hour_of_half != none || minute != none ||
           second != none;
  }
  // The seconds of the time of the day.
  int64_t time(bool &good) const {
    int hours = hour;
    if (hours == none && hour_of_half != none) {
      hours = hour_of_half % 12 + (half == 1 ? 12 : 0);
    } else if (hours != none && half != none &&
               hours % 12 + half * 12 != hours) {
      good = false;
    }
    int64_t seconds = 0;
    if (hours != none) {
      seconds += int64_t(hours) * 3600;
    }
    if (minute != none) {
      seconds += minute * 60;
    }
    if (second != none) {
      seconds += second;
    }
    return seconds;
  }
  chrono::year get_year(bool &good) const {
    int value = year;
    if (value == none && year_of_century != none) {
      value = century != none
                  ? century * 100 + year_of_century
                  : year_of_century + (year_of_century < 69 ? 2000 : 1900);
    } else if (value == none && century != none) {
      value = century * 100;
    } else if (value != none &&
               ((year_of_century != none &&
                 (value % 100 + 100) % 100 != year_of_century))) {
      good = false;
    }
    if (value == none) {
      good = false;
      return chrono::year(0);
    }
    return chrono::year(value);
  }
  // The date, of whatever says it.
  sys_days date(bool &good) const {
    sys_days result;
    if (week_year != none || (week != none && week_year_of_century != none)) {
      const int iso_year = week_year != none
                               ? week_year
                               : week_year_of_century +
                                     (week_year_of_century < 69 ? 2000 : 1900);
      if (week == none || weekday == none) {
        good = false;
        return result;
      }
      const sys_days first(chrono::year(iso_year) / January / 4);
      const chrono::weekday start(first);
      result = first - (start - Monday) + chrono::days((week - 1) * 7) +
               (chrono::weekday(static_cast<unsigned>(weekday)) - Monday);
      return result;
    }
    const chrono::year y = get_year(good);
    if (!good) {
      return result;
    }
    if (month != none && day != none) {
      const year_month_day ymd(y, chrono::month(static_cast<unsigned>(month)),
                               chrono::day(static_cast<unsigned>(day)));
      if (!ymd.ok()) {
        good = false;
        return result;
      }
      result = sys_days(ymd);
    } else if (day_of_year != none) {
      if (day_of_year < 1 || day_of_year > (y.is_leap() ? 366 : 365)) {
        good = false;
        return result;
      }
      result = sys_days(y / January / 1) + chrono::days(day_of_year - 1);
    } else if (weekday != none &&
               (week_from_sunday != none || week_from_monday != none)) {
      const bool sunday = week_from_sunday != none;
      const chrono::weekday start = sunday ? Sunday : Monday;
      const sys_days first(y / January / start[1]);
      result = first +
               chrono::days(
                   ((sunday ? week_from_sunday : week_from_monday) - 1) * 7) +
               (chrono::weekday(static_cast<unsigned>(weekday)) - start);
      if (year_month_day(result).year() != y) {
        good = false;
      }
    } else {
      good = false;
    }
    return result;
  }
};

// Reads the parts from a stream, as the format says.
template <class CharT, class Traits> class __time_reader {
public:
  __time_reader(basic_istream<CharT, Traits> &in, __parsed &parsed,
                basic_string<CharT, Traits> &name, unsigned digits)
      : in_(in), parsed_(parsed), name_(name), digits_(digits) {}

  bool read(const CharT *format) {
    while (*format != CharT() && good_) {
      const CharT c = *format;
      ++format;
      if (c == CharT('%')) {
        int width = 0;
        bool has_width = false;
        char modifier = 0;
        while (*format >= CharT('0') && *format <= CharT('9')) {
          width = width * 10 + static_cast<int>(*format - CharT('0'));
          has_width = true;
          ++format;
        }
        if (*format == CharT('E') || *format == CharT('O')) {
          modifier = static_cast<char>(*format);
          ++format;
        }
        if (*format == CharT()) {
          return false;
        }
        convert(static_cast<char>(*format), modifier, has_width ? width : 0);
        ++format;
      } else if (is_space(c)) {
        skip_spaces();
      } else if (!at_end() && peek() == c) {
        in_.get();
      } else {
        good_ = false;
      }
    }
    return good_;
  }

private:
  static bool is_space(CharT c) {
    return c == CharT(' ') || (c >= CharT('\t') && c <= CharT('\r'));
  }
  bool at_end() {
    return !in_.good() || Traits::eq_int_type(in_.peek(), Traits::eof());
  }
  CharT peek() { return Traits::to_char_type(in_.peek()); }
  void skip_spaces() {
    while (!at_end() && is_space(peek())) {
      in_.get();
    }
  }
  bool digit(int &value) {
    if (at_end() || peek() < CharT('0') || peek() > CharT('9')) {
      return false;
    }
    value = static_cast<int>(peek() - CharT('0'));
    in_.get();
    return true;
  }
  void number(int &to, int width, int min, int max, bool is_signed = false) {
    int64_t value = 0;
    int count = 0;
    bool negative = false;
    if (is_signed && !at_end() &&
        (peek() == CharT('-') || peek() == CharT('+'))) {
      negative = peek() == CharT('-');
      in_.get();
      --width;
    }
    for (int next = 0; count < width && digit(next); ++count) {
      value = value * 10 + next;
    }
    value = negative ? -value : value;
    if (count == 0 || value < min || value > max) {
      good_ = false;
    } else {
      to = static_cast<int>(value);
    }
  }
  void expect(char c) {
    if (at_end() || peek() != CharT(c)) {
      good_ = false;
    } else {
      in_.get();
    }
  }
  static char lower(CharT c) {
    return c >= CharT('A') && c <= CharT('Z')
               ? static_cast<char>(c - CharT('A') + CharT('a'))
               : static_cast<char>(c);
  }
  // A name, or its first three letters.
  template <class Name> void word(int &to, int count, Name get) {
    string read;
    while (read.size() < 3 && !at_end()) {
      read += lower(peek());
      in_.get();
    }
    for (int i = 0; i < count; ++i) {
      const string_view name = get(static_cast<unsigned>(i));
      bool same = read.size() == 3;
      for (size_t n = 0; same && n < 3; ++n) {
        same = lower(CharT(name[n])) == read[n];
      }
      if (!same) {
        continue;
      }
      to = i;
      if (name.size() == 3 || at_end() || lower(peek()) != name[3]) {
        return;
      }
      for (size_t n = 3; n < name.size(); ++n) {
        expect_letter(name[n]);
      }
      return;
    }
    good_ = false;
  }
  void expect_letter(char c) {
    if (at_end() || lower(peek()) != c) {
      good_ = false;
    } else {
      in_.get();
    }
  }
  void offset(bool with_colon) {
    int sign = 1;
    if (!at_end() && (peek() == CharT('-') || peek() == CharT('+'))) {
      sign = peek() == CharT('-') ? -1 : 1;
      in_.get();
    }
    int hours = 0;
    int minutes = 0;
    if (with_colon) {
      number(hours, 2, 0, 99);
      if (good_ && !at_end() && peek() == CharT(':')) {
        in_.get();
        number(minutes, 2, 0, 59);
      }
    } else {
      int ones = 0;
      if (!digit(hours) || !digit(ones)) {
        good_ = false;
        return;
      }
      hours = hours * 10 + ones;
      if (!at_end() && peek() >= CharT('0') && peek() <= CharT('9')) {
        number(minutes, 2, 0, 59);
      }
    }
    if (good_) {
      parsed_.offset = sign * (hours * 60 + minutes);
    }
  }
  void seconds(int width, char modifier) {
    number(parsed_.second, width ? std::min(width, 2) : 2, 0, 60);
    if (!good_ || digits_ == 0 || modifier == 'O' || at_end() ||
        (peek() != CharT('.') && peek() != CharT(','))) {
      return;
    }
    in_.get();
    int64_t fraction = 0;
    unsigned count = 0;
    for (int next = 0; count < digits_ && digit(next); ++count) {
      fraction = fraction * 10 + next;
    }
    if (count == 0) {
      good_ = false;
    }
    for (; count < digits_; ++count) {
      fraction *= 10;
    }
    parsed_.fraction = fraction;
  }
  void all(const char *format) {
    for (; *format != '\0' && good_; ++format) {
      if (*format == '%') {
        ++format;
        convert(*format, 0, 0);
      } else if (*format == ' ') {
        skip_spaces();
      } else {
        expect(*format);
      }
    }
  }
  void convert(char letter, char modifier, int width) {
    switch (letter) {
    case 'a':
    case 'A':
      word(parsed_.weekday, 7, __format::__weekday_name);
      break;
    case 'b':
    case 'B':
    case 'h':
      word(parsed_.month, 12,
           [](unsigned i) { return __format::__month_name(i + 1); });
      if (good_) {
        ++parsed_.month;
      }
      break;
    case 'c':
      all("%a %b %e %T %Y");
      break;
    case 'C':
      number(parsed_.century, width ? width : 2, -99, 99, true);
      break;
    case 'd':
    case 'e':
      if (letter == 'e') {
        skip_spaces();
      }
      number(parsed_.day, width ? width : 2, 1, 31);
      break;
    case 'D':
    case 'x':
      all("%m/%d/%y");
      break;
    case 'F':
      number(parsed_.year, width ? width : 4, -32767, 32767, true);
      if (good_) {
        all("-%m-%d");
      }
      break;
    case 'g':
      number(parsed_.week_year_of_century, width ? width : 2, 0, 99);
      break;
    case 'G':
      number(parsed_.week_year, width ? width : 4, -32767, 32767, true);
      break;
    case 'H':
      number(parsed_.hour, width ? width : 2, 0, 23);
      break;
    case 'I':
      number(parsed_.hour_of_half, width ? width : 2, 1, 12);
      break;
    case 'j': {
      int value = 0;
      number(value, width ? width : 3, 0, 999999999);
      parsed_.day_of_year = value;
      parsed_.days = value;
      break;
    }
    case 'm':
      number(parsed_.month, width ? width : 2, 1, 12);
      break;
    case 'M':
      number(parsed_.minute, width ? width : 2, 0, 59);
      break;
    case 'n':
      if (at_end() || !is_space(peek())) {
        good_ = false;
      } else {
        in_.get();
      }
      break;
    case 'p': {
      char half = at_end() ? '\0' : lower(peek());
      if (half != 'a' && half != 'p') {
        good_ = false;
        break;
      }
      in_.get();
      expect_letter('m');
      parsed_.half = half == 'p' ? 1 : 0;
      break;
    }
    case 'r':
      all("%I:%M:%S %p");
      break;
    case 'R':
      all("%H:%M");
      break;
    case 'S':
      seconds(width, modifier);
      break;
    case 't':
      if (!at_end() && is_space(peek())) {
        in_.get();
      }
      break;
    case 'T':
    case 'X':
      all("%H:%M:%S");
      break;
    case 'u':
      number(parsed_.weekday, width ? width : 1, 1, 7);
      if (good_) {
        parsed_.weekday %= 7;
      }
      break;
    case 'w':
      number(parsed_.weekday, width ? width : 1, 0, 6);
      break;
    case 'U':
      number(parsed_.week_from_sunday, width ? width : 2, 0, 53);
      break;
    case 'V':
      number(parsed_.week, width ? width : 2, 1, 53);
      break;
    case 'W':
      number(parsed_.week_from_monday, width ? width : 2, 0, 53);
      break;
    case 'y':
      number(parsed_.year_of_century, width ? width : 2, 0, 99);
      break;
    case 'Y':
      number(parsed_.year, width ? width : 4, -32767, 32767, true);
      break;
    case 'z':
      offset(modifier != 0);
      break;
    case 'Z':
      name_.clear();
      while (!at_end() && ((lower(peek()) >= 'a' && lower(peek()) <= 'z') ||
                           (peek() >= CharT('0') && peek() <= CharT('9')) ||
                           peek() == CharT('_') || peek() == CharT('/') ||
                           peek() == CharT('+') || peek() == CharT('-'))) {
        name_ += peek();
        in_.get();
      }
      good_ = !name_.empty();
      break;
    case '%':
      expect('%');
      break;
    default:
      good_ = false;
    }
  }

  basic_istream<CharT, Traits> &in_;
  __parsed &parsed_;
  basic_string<CharT, Traits> &name_;
  unsigned digits_;
  bool good_ = true;
};

// Makes a value of the parts, and says whether they are enough.
inline bool __make(day &d, const __parsed &p) {
  d = day(static_cast<unsigned>(p.day));
  return p.day != __parsed::none;
}
inline bool __make(month &m, const __parsed &p) {
  m = month(static_cast<unsigned>(p.month));
  return p.month != __parsed::none;
}
inline bool __make(year &y, const __parsed &p) {
  bool good = true;
  y = p.get_year(good);
  return good;
}
inline bool __make(weekday &d, const __parsed &p) {
  d = weekday(static_cast<unsigned>(p.weekday));
  return p.weekday != __parsed::none;
}
inline bool __make(month_day &d, const __parsed &p) {
  month m{};
  day in{};
  const bool good = chrono::__make(m, p) && chrono::__make(in, p);
  d = m / in;
  return good && d.ok();
}
inline bool __make(year_month &d, const __parsed &p) {
  month m{};
  bool good = chrono::__make(m, p);
  d = p.get_year(good) / m;
  return good;
}
inline bool __make(year_month_day &d, const __parsed &p) {
  bool good = true;
  d = year_month_day(p.date(good));
  return good;
}
// The time of the day with its fraction.
template <class Duration>
typename hh_mm_ss<Duration>::precision __time_of(const __parsed &p,
                                                 bool &good) {
  using precision = typename hh_mm_ss<Duration>::precision;
  return precision(seconds(p.time(good))) +
         precision(static_cast<typename precision::rep>(p.fraction));
}
template <class Rep, class Period>
bool __make(duration<Rep, Period> &d, const __parsed &p) {
  typedef duration<Rep, Period> Duration;
  bool good = p.has_time() || p.days != __parsed::none;
  auto time = chrono::__time_of<Duration>(p, good);
  if (p.days != __parsed::none) {
    time += days(p.days);
  }
  d = chrono::duration_cast<Duration>(time);
  return good;
}
template <class Duration>
bool __make(local_time<Duration> &t, const __parsed &p) {
  bool good = true;
  const sys_days date = p.date(good);
  const auto time = chrono::__time_of<Duration>(p, good);
  if (p.second == 60) {
    good = false;
  }
  t = chrono::time_point_cast<Duration>(local_days(date.time_since_epoch()) +
                                        time);
  return good;
}
template <class Duration>
bool __make(sys_time<Duration> &t, const __parsed &p) {
  local_time<Duration> local;
  if (!chrono::__make(local, p)) {
    return false;
  }
  t = sys_time<Duration>(local.time_since_epoch());
  if (p.offset != __parsed::none) {
    t -= chrono::duration_cast<Duration>(minutes(p.offset));
  }
  return true;
}
template <class Duration>
bool __make(utc_time<Duration> &t, const __parsed &p) {
  // The last second of a minute may be a leap second.
  __parsed before = p;
  if (p.second == 60) {
    before.second = 59;
  }
  sys_time<Duration> time;
  if (!chrono::__make(time, before)) {
    return false;
  }
  t = chrono::time_point_cast<Duration>(utc_clock::from_sys(time));
  if (p.second == 60) {
    t += chrono::duration_cast<Duration>(seconds(1));
    return chrono::get_leap_second_info(t).is_leap_second;
  }
  return true;
}
template <class Duration>
bool __make(tai_time<Duration> &t, const __parsed &p) {
  sys_time<Duration> time;
  const bool good = chrono::__make(time, p);
  t = tai_time<Duration>(
      chrono::duration_cast<Duration>(time.time_since_epoch() + days(4383)));
  return good;
}
template <class Duration>
bool __make(gps_time<Duration> &t, const __parsed &p) {
  sys_time<Duration> time;
  const bool good = chrono::__make(time, p);
  t = gps_time<Duration>(
      chrono::duration_cast<Duration>(time.time_since_epoch() - days(3657)));
  return good;
}
template <class Duration>
bool __make(file_time<Duration> &t, const __parsed &p) {
  sys_time<Duration> time;
  const bool good = chrono::__make(time, p);
  t = chrono::time_point_cast<Duration>(file_clock::from_sys(time));
  return good;
}

template <class T> struct __fraction_width {
  static constexpr unsigned value = 0;
};
template <class Rep, class Period>
struct __fraction_width<duration<Rep, Period>> {
  static constexpr unsigned value =
      hh_mm_ss<duration<Rep, Period>>::fractional_width;
};
template <class Clock, class Duration>
struct __fraction_width<time_point<Clock, Duration>>
    : __fraction_width<Duration> {};

template <class T>
concept __is_parsable = requires(T &value, const __parsed &parsed) {
  chrono::__make(value, parsed);
};

template <class CharT, class Traits, __is_parsable T>
basic_istream<CharT, Traits> &
from_stream(basic_istream<CharT, Traits> &in, const CharT *format, T &value,
            basic_string<CharT, Traits> *name = nullptr,
            minutes *offset = nullptr) {
  if (!in.good()) {
    in.setstate(ios_base::failbit);
  } else {
    __parsed parsed;
    basic_string<CharT, Traits> zone;
    __time_reader<CharT, Traits> reader(in, parsed, zone,
                                        __fraction_width<T>::value);
    T result{};
    if (reader.read(format) && chrono::__make(result, parsed)) {
      value = result;
      if (name) {
        *name = zone;
      }
      if (offset && parsed.offset != __parsed::none) {
        *offset = minutes(parsed.offset);
      }
    } else {
      in.setstate(ios_base::failbit);
    }
  }
  return in;
}

template <class CharT, class Traits, class T> struct __time_parser {
  const CharT *format;
  T *value;
  basic_string<CharT, Traits> *name;
  minutes *offset;

  friend basic_istream<CharT, Traits> &
  operator>>(basic_istream<CharT, Traits> &in, const __time_parser &parser) {
    return chrono::from_stream(in, parser.format, *parser.value, parser.name,
                               parser.offset);
  }
};

template <class CharT, __is_parsable T>
__time_parser<CharT, char_traits<CharT>, T> parse(const CharT *format,
                                                  T &value) {
  return {format, &value, nullptr, nullptr};
}
template <class CharT, class Traits, __is_parsable T>
__time_parser<CharT, Traits, T> parse(const basic_string<CharT, Traits> &format,
                                      T &value) {
  return {format.c_str(), &value, nullptr, nullptr};
}
template <class CharT, class Traits, __is_parsable T>
__time_parser<CharT, Traits, T> parse(const CharT *format, T &value,
                                      basic_string<CharT, Traits> &name) {
  return {format, &value, &name, nullptr};
}
template <class CharT, class Traits, __is_parsable T>
__time_parser<CharT, Traits, T> parse(const basic_string<CharT, Traits> &format,
                                      T &value,
                                      basic_string<CharT, Traits> &name) {
  return {format.c_str(), &value, &name, nullptr};
}
template <class CharT, __is_parsable T>
__time_parser<CharT, char_traits<CharT>, T> parse(const CharT *format, T &value,
                                                  minutes &offset) {
  return {format, &value, nullptr, &offset};
}
template <class CharT, class Traits, __is_parsable T>
__time_parser<CharT, Traits, T> parse(const basic_string<CharT, Traits> &format,
                                      T &value, minutes &offset) {
  return {format.c_str(), &value, nullptr, &offset};
}
template <class CharT, class Traits, __is_parsable T>
__time_parser<CharT, Traits, T> parse(const CharT *format, T &value,
                                      basic_string<CharT, Traits> &name,
                                      minutes &offset) {
  return {format, &value, &name, &offset};
}
template <class CharT, class Traits, __is_parsable T>
__time_parser<CharT, Traits, T>
parse(const basic_string<CharT, Traits> &format, T &value,
      basic_string<CharT, Traits> &name, minutes &offset) {
  return {format.c_str(), &value, &name, &offset};
}
} // namespace chrono
} // namespace std
#endif
