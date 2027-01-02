// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [time.format]. What there is to write of a date or a time is collected first,
// so that the conversions don't depend on its type. Names are those of the C
// locale.
#ifndef CPP2RUST_LIBRARY_CHRONO_IO
#define CPP2RUST_LIBRARY_CHRONO_IO

#include <bits/cpp2rust_time_zone.h>
#include <chrono>

// Not a system header, even if one includes it.
# 16 "bits/chrono_io.h"
namespace std {
namespace __format {
// The parts of a date or a time that a conversion needs.
inline constexpr int __chrono_year = 1;
inline constexpr int __chrono_month = 2;
inline constexpr int __chrono_day = 4;
inline constexpr int __chrono_weekday = 8;
inline constexpr int __chrono_time = 16;
inline constexpr int __chrono_zone = 32;
inline constexpr int __chrono_duration = 128;
inline constexpr int __chrono_date = 15;
inline constexpr int __chrono_date_time = 31;
inline constexpr int __chrono_all = 63;

struct __chrono_fields {
  int parts = 0;
  bool is_negative = false;
  int year = 0;
  unsigned month = 0;
  unsigned day = 0;
  unsigned weekday = 0;
  int64_t days = 0;
  int64_t hours = 0;
  int64_t minutes = 0;
  int64_t seconds = 0;
  // The seconds with their fraction.
  string precise_seconds;
  string count;
  string unit;
  bool has_abbreviation = false;
  string abbreviation;
  bool has_offset = false;
  int64_t offset = 0;
};

inline string __two_digits(int64_t n) {
  string text(2, '9');
  if (n >= 0 && n <= 99) {
    text[0] = static_cast<char>('0' + n / 10);
    text[1] = static_cast<char>('0' + n % 10);
  }
  return text;
}

inline void __set_date(__chrono_fields &fields, const chrono::sys_days &date) {
  const chrono::year_month_day ymd(date);
  fields.year = int(ymd.year());
  fields.month = unsigned(ymd.month());
  fields.day = unsigned(ymd.day());
  fields.weekday = chrono::weekday(date).c_encoding();
  fields.days = date.time_since_epoch().count();
}
template <class Duration>
void __set_time(__chrono_fields &fields,
                const chrono::hh_mm_ss<Duration> &time) {
  using precision = typename chrono::hh_mm_ss<Duration>::precision;
  constexpr unsigned width = chrono::hh_mm_ss<Duration>::fractional_width;
  fields.is_negative = time.is_negative();
  fields.hours = time.hours().count();
  fields.minutes = time.minutes().count();
  fields.seconds = time.seconds().count();
  fields.precise_seconds = __format::__two_digits(fields.seconds);
  if constexpr (width != 0) {
    if constexpr (is_floating_point_v<typename precision::rep>) {
      const auto seconds =
          chrono::duration<typename precision::rep>(time.subseconds()).count() +
          static_cast<typename precision::rep>(fields.seconds);
      fields.precise_seconds =
          std::format("{:#0{}.{}f}", seconds, 3 + width, width);
    } else {
      fields.precise_seconds += '.';
      fields.precise_seconds +=
          std::format("{:0{}}", time.subseconds().count(), width);
    }
  }
}

inline string __unit_suffix(intmax_t num, intmax_t den) {
  if (num == 1) {
    switch (den) {
    case 1:
      return "s";
    case 10:
      return "ds";
    case 100:
      return "cs";
    case 1000:
      return "ms";
    case 1000000:
      return "us";
    case 1000000000:
      return "ns";
    case 1000000000000:
      return "ps";
    case 1000000000000000:
      return "fs";
    case 1000000000000000000:
      return "as";
    }
  }
  if (den != 1) {
    return std::format("[{}/{}]s", num, den);
  }
  switch (num) {
  case 10:
    return "das";
  case 100:
    return "hs";
  case 1000:
    return "ks";
  case 1000000:
    return "Ms";
  case 1000000000:
    return "Gs";
  case 1000000000000:
    return "Ts";
  case 1000000000000000:
    return "Ps";
  case 1000000000000000000:
    return "Es";
  case 60:
    return "min";
  case 3600:
    return "h";
  case 86400:
    return "d";
  }
  return std::format("[{}]s", num);
}

inline const char *__weekday_name(unsigned day) {
  constexpr const char *names[] = {"Sunday",   "Monday", "Tuesday", "Wednesday",
                                   "Thursday", "Friday", "Saturday"};
  if (day > 6) {
    std::__throw_format_error("format error: invalid weekday");
  }
  return names[day];
}
inline const char *__month_name(unsigned month) {
  constexpr const char *names[] = {
      "January", "February", "March",     "April",   "May",      "June",
      "July",    "August",   "September", "October", "November", "December"};
  if (month < 1 || month > 12) {
    std::__throw_format_error("format error: invalid month");
  }
  return names[month - 1];
}

// The parts that a conversion needs. Throws if there isn't one with the letter
// and the modifier.
inline int __chrono_needs(char letter, char modifier, bool of_duration) {
  const string_view with_e = "cCxXyYz";
  const string_view with_o = "deHImMSuwUVWyz";
  int parts = 0;
  switch (letter) {
  case 'a':
  case 'A':
  case 'u':
  case 'w':
    parts = __chrono_weekday;
    break;
  case 'b':
  case 'h':
  case 'B':
  case 'm':
    parts = __chrono_month;
    break;
  case 'c':
    parts = __chrono_date_time;
    break;
  case 'C':
  case 'y':
  case 'Y':
    parts = __chrono_year;
    break;
  case 'd':
  case 'e':
    parts = __chrono_day;
    break;
  case 'j':
    parts = of_duration ? 0 : __chrono_date;
    break;
  case 'D':
  case 'F':
  case 'g':
  case 'G':
  case 'U':
  case 'V':
  case 'W':
  case 'x':
    parts = __chrono_date;
    break;
  case 'H':
  case 'I':
  case 'M':
  case 'p':
  case 'r':
  case 'R':
  case 'T':
  case 'S':
  case 'X':
    parts = __chrono_time;
    break;
  case 'q':
  case 'Q':
    parts = __chrono_duration;
    break;
  case 'z':
  case 'Z':
    parts = __chrono_zone;
    break;
  case 'n':
  case 't':
  case '%':
    break;
  default:
    std::__throw_format_error(
        "chrono format error: invalid  specifier in chrono-specs");
  }
  if ((modifier == 'E' && with_e.find(letter) == string_view::npos) ||
      (modifier == 'O' && with_o.find(letter) == string_view::npos)) {
    std::__throw_format_error(
        "chrono format error: invalid  modifier in chrono-specs");
  }
  return parts;
}

struct __chrono_writer {
  __chrono_fields fields;
  string out;

  void sign() {
    if (fields.is_negative) {
      out += '-';
      fields.is_negative = false;
    }
  }
  void year(int year, char letter) {
    const int absolute = year < 0 ? -year : year;
    if (letter != 'y') {
      int century = absolute / 100;
      if (year < 0) {
        out += '-';
        if (letter == 'C' && century * 100 != absolute) {
          ++century;
        }
      }
      if (century >= 100) {
        out += std::to_string(century / 100);
        century %= 100;
      }
      out += __format::__two_digits(century);
    }
    if (letter != 'C') {
      out += __format::__two_digits(absolute % 100);
    }
  }
  void week(char letter) {
    chrono::sys_days date{chrono::days(fields.days)};
    chrono::sys_days first;
    if (letter == 'V') {
      // The first week is that of the first Thursday.
      date += chrono::Thursday - chrono::Monday -
              (chrono::weekday(date) - chrono::Monday);
      first = chrono::year_month_day(date).year() / chrono::January / 1;
    } else {
      const chrono::weekday start =
          letter == 'U' ? chrono::Sunday : chrono::Monday;
      first = chrono::year(fields.year) / chrono::January / start[1];
    }
    const int64_t n = (date - first).count();
    out += __format::__two_digits(n < 0 ? 0 : n / 7 + 1);
  }
  void zone_offset(bool with_colon) {
    if (!fields.has_offset) {
      no_time_zone();
    }
    const int64_t offset = fields.offset < 0 ? -fields.offset : fields.offset;
    out += fields.offset < 0 ? '-' : '+';
    out += __format::__two_digits(offset / 3600);
    if (with_colon) {
      out += ':';
    }
    out += __format::__two_digits(offset / 60 % 60);
  }
  static void no_time_zone() {
    std::__throw_format_error(
        "format error: no timezone available for %Z or %z");
  }

  void convert(char letter, char modifier) {
    switch (letter) {
    case 'a':
      out += string_view(__format::__weekday_name(fields.weekday)).substr(0, 3);
      break;
    case 'A':
      out += __format::__weekday_name(fields.weekday);
      break;
    case 'b':
    case 'h':
      out += string_view(__format::__month_name(fields.month)).substr(0, 3);
      break;
    case 'B':
      out += __format::__month_name(fields.month);
      break;
    case 'c':
      convert('a', 0);
      out += ' ';
      convert('b', 0);
      out += ' ';
      convert('e', 0);
      out += ' ';
      convert('X', 0);
      out += ' ';
      convert('Y', 0);
      break;
    case 'C':
    case 'y':
    case 'Y':
      year(fields.year, letter);
      break;
    case 'd':
      out += __format::__two_digits(fields.day);
      break;
    case 'e':
      out += __format::__two_digits(fields.day);
      if (fields.day < 10) {
        out[out.size() - 2] = ' ';
      }
      break;
    case 'D':
    case 'x':
      out += __format::__two_digits(fields.month);
      out += '/';
      out += __format::__two_digits(fields.day);
      out += '/';
      year(fields.year, 'y');
      break;
    case 'F':
      out += std::format("{:04}-", fields.year);
      out += __format::__two_digits(fields.month);
      out += '-';
      out += __format::__two_digits(fields.day);
      break;
    case 'g':
    case 'G': {
      const chrono::sys_days date{chrono::days(fields.days)};
      const chrono::sys_days thursday =
          date + chrono::days(3) - (chrono::weekday(date) - chrono::Monday);
      year(int(chrono::year_month_day(thursday).year()),
           letter == 'g' ? 'y' : 'Y');
      break;
    }
    case 'H':
      sign();
      out += __format::__two_digits(fields.hours);
      break;
    case 'I':
      sign();
      out += __format::__two_digits(
          fields.hours == 0
              ? 12
              : (fields.hours > 12 ? fields.hours - 12 : fields.hours));
      break;
    case 'j':
      sign();
      if (fields.parts & __chrono_duration) {
        out += std::to_string(fields.days);
      } else {
        const chrono::sys_days first =
            chrono::year(fields.year) / chrono::January / 1;
        out += std::format("{:03}",
                           fields.days + 1 - first.time_since_epoch().count());
      }
      break;
    case 'm':
      out += __format::__two_digits(fields.month);
      break;
    case 'M':
      sign();
      out += __format::__two_digits(fields.minutes);
      break;
    case 'n':
      out += '\n';
      break;
    case 'p':
      out += fields.hours >= 12 ? "PM" : "AM";
      break;
    case 'q':
      out += fields.unit;
      break;
    case 'Q':
      sign();
      out += fields.count;
      break;
    case 'r':
      convert('I', 0);
      out += ':';
      convert('M', 0);
      out += ':';
      convert('S', 'O');
      out += ' ';
      convert('p', 0);
      break;
    case 'R':
      sign();
      out += std::format("{:02}:", fields.hours);
      out += __format::__two_digits(fields.minutes);
      break;
    case 'S':
      sign();
      out += modifier ? __format::__two_digits(fields.seconds)
                      : fields.precise_seconds;
      break;
    case 't':
      out += '\t';
      break;
    case 'T':
      convert('R', 0);
      out += ':';
      convert('S', 0);
      break;
    case 'u':
      out += static_cast<char>('0' + (fields.weekday ? fields.weekday : 7));
      break;
    case 'U':
    case 'V':
    case 'W':
      week(letter);
      break;
    case 'w':
      out += static_cast<char>('0' + fields.weekday);
      break;
    case 'X':
      convert('R', 0);
      out += ':';
      convert('S', 'O');
      break;
    case 'z':
      zone_offset(modifier != 0);
      break;
    case 'Z':
      if (!fields.has_abbreviation) {
        no_time_zone();
      }
      out += fields.abbreviation;
      break;
    case '%':
      out += '%';
      break;
    }
  }
};

// Writes the parts of a date or a time as the specification says.
template <class CharT>
basic_string<CharT> __write_chrono(const __chrono_fields &fields,
                                   basic_string_view<CharT> spec) {
  basic_string<CharT> text;
  __chrono_writer writer;
  writer.fields = fields;
  for (size_t i = 0; i < spec.size(); ++i) {
    if (spec[i] != '%') {
      text += spec[i];
      continue;
    }
    ++i;
    char modifier = 0;
    if (i < spec.size() && (spec[i] == 'E' || spec[i] == 'O')) {
      modifier = static_cast<char>(spec[i]);
      ++i;
    }
    const char letter = static_cast<char>(spec[i]);
    writer.convert(letter, modifier);
    text.append(writer.out.begin(), writer.out.end());
    writer.out.clear();
  }
  return text;
}
inline string __write_chrono(const __chrono_fields &fields, const char *spec) {
  return __format::__write_chrono(fields, string_view(spec));
}
} // namespace __format

namespace chrono {
namespace __detail {
template <class Duration> struct __local_time_fmt {
  local_time<Duration> time;
  const string *abbreviation;
  const seconds *offset;
};
} // namespace __detail
template <class Duration>
__detail::__local_time_fmt<Duration>
local_time_format(local_time<Duration> time,
                  const string *abbreviation = nullptr,
                  const seconds *offset = nullptr) {
  return __detail::__local_time_fmt<Duration>{time, abbreviation, offset};
}

// The parts of each type.
template <class Rep, class Period>
__format::__chrono_fields __fields(const duration<Rep, Period> &d) {
  __format::__chrono_fields fields;
  const hh_mm_ss<duration<Rep, Period>> time(d);
  __format::__set_time(fields, time);
  fields.parts = __format::__chrono_duration | __format::__chrono_time;
  duration<Rep, Period> absolute = d;
  if constexpr (numeric_limits<Rep>::is_signed) {
    if (fields.is_negative) {
      absolute = -d;
    }
  }
  fields.days = chrono::duration_cast<days>(absolute).count();
  fields.count = std::format("{}", absolute.count());
  fields.unit = __format::__unit_suffix(Period::type::num, Period::type::den);
  return fields;
}
template <class Duration>
__format::__chrono_fields __fields(const hh_mm_ss<Duration> &time) {
  __format::__chrono_fields fields;
  __format::__set_time(fields, time);
  fields.parts = __format::__chrono_time;
  return fields;
}
template <class Duration>
__format::__chrono_fields __time_point_fields(const Duration &time) {
  __format::__chrono_fields fields;
  const days date = chrono::floor<days>(time);
  __format::__set_date(fields, sys_days(date));
  __format::__set_time(fields, chrono::hh_mm_ss(time - date));
  fields.parts = __format::__chrono_date_time;
  return fields;
}
template <class Duration>
__format::__chrono_fields __fields(const sys_time<Duration> &time) {
  __format::__chrono_fields fields =
      chrono::__time_point_fields(time.time_since_epoch());
  fields.parts = __format::__chrono_all;
  fields.has_abbreviation = true;
  fields.abbreviation = "UTC";
  fields.has_offset = true;
  return fields;
}
template <class Duration>
__format::__chrono_fields __fields(const file_time<Duration> &time) {
  return chrono::__fields(file_clock::to_sys(time));
}
template <class Duration>
__format::__chrono_fields __fields(const local_time<Duration> &time) {
  return chrono::__time_point_fields(time.time_since_epoch());
}
template <class Duration>
__format::__chrono_fields __fields(const utc_time<Duration> &time) {
  const leap_second_info leap = chrono::get_leap_second_info(time);
  // A leap second is the last one of its minute.
  __format::__chrono_fields fields =
      chrono::__time_point_fields(time.time_since_epoch() - leap.elapsed);
  if (leap.is_leap_second) {
    fields.precise_seconds.replace(0, 2, "60");
    fields.seconds = 60;
  }
  fields.parts = __format::__chrono_all;
  fields.has_abbreviation = true;
  fields.abbreviation = "UTC";
  fields.has_offset = true;
  return fields;
}
template <class Duration>
__format::__chrono_fields __fields(const tai_time<Duration> &time) {
  __format::__chrono_fields fields =
      chrono::__time_point_fields(time.time_since_epoch() - days(4383));
  fields.parts = __format::__chrono_all;
  fields.has_abbreviation = true;
  fields.abbreviation = "TAI";
  fields.has_offset = true;
  return fields;
}
template <class Duration>
__format::__chrono_fields __fields(const gps_time<Duration> &time) {
  __format::__chrono_fields fields =
      chrono::__time_point_fields(time.time_since_epoch() + days(3657));
  fields.parts = __format::__chrono_all;
  fields.has_abbreviation = true;
  fields.abbreviation = "GPS";
  fields.has_offset = true;
  return fields;
}
inline __format::__chrono_fields __fields(const sys_info &info) {
  __format::__chrono_fields fields;
  fields.parts = __format::__chrono_zone;
  fields.has_abbreviation = true;
  fields.abbreviation = info.abbrev;
  fields.has_offset = true;
  fields.offset = info.offset.count();
  return fields;
}
inline __format::__chrono_fields __fields(const local_info &) {
  return __format::__chrono_fields();
}
template <class Duration, class Zone>
__format::__chrono_fields __fields(const zoned_time<Duration, Zone> &time) {
  const sys_info info = time.get_info();
  __format::__chrono_fields fields =
      chrono::__fields(time.get_sys_time() + info.offset);
  fields.abbreviation = info.abbrev;
  fields.offset = info.offset.count();
  return fields;
}
template <class Duration>
__format::__chrono_fields
__fields(const __detail::__local_time_fmt<Duration> &time) {
  __format::__chrono_fields fields = chrono::__fields(time.time);
  fields.parts = __format::__chrono_all;
  if (time.abbreviation) {
    fields.has_abbreviation = true;
    fields.abbreviation = *time.abbreviation;
  }
  if (time.offset) {
    fields.has_offset = true;
    fields.offset = time.offset->count();
  }
  return fields;
}
inline __format::__chrono_fields __fields(const day &d) {
  __format::__chrono_fields fields;
  fields.parts = __format::__chrono_day;
  fields.day = unsigned(d);
  return fields;
}
inline __format::__chrono_fields __fields(const month &m) {
  __format::__chrono_fields fields;
  fields.parts = __format::__chrono_month;
  fields.month = unsigned(m);
  return fields;
}
inline __format::__chrono_fields __fields(const year &y) {
  __format::__chrono_fields fields;
  fields.parts = __format::__chrono_year;
  fields.year = int(y);
  return fields;
}
inline __format::__chrono_fields __fields(const weekday &day) {
  __format::__chrono_fields fields;
  fields.parts = __format::__chrono_weekday;
  fields.weekday = day.c_encoding();
  return fields;
}
inline __format::__chrono_fields __fields(const weekday_indexed &day) {
  return chrono::__fields(day.weekday());
}
inline __format::__chrono_fields __fields(const weekday_last &day) {
  return chrono::__fields(day.weekday());
}
inline __format::__chrono_fields __fields(const month_day &date) {
  __format::__chrono_fields fields = chrono::__fields(date.month());
  fields.parts = __format::__chrono_month | __format::__chrono_day;
  fields.day = unsigned(date.day());
  return fields;
}
inline __format::__chrono_fields __fields(const month_day_last &date) {
  // Its day depends on the year.
  return chrono::__fields(date.month());
}
inline __format::__chrono_fields __fields(const month_weekday &date) {
  __format::__chrono_fields fields =
      chrono::__fields(date.weekday_indexed().weekday());
  fields.parts = __format::__chrono_month | __format::__chrono_weekday;
  fields.month = unsigned(date.month());
  return fields;
}
inline __format::__chrono_fields __fields(const month_weekday_last &date) {
  return chrono::__fields(date.month() / date.weekday_last().weekday()[1]);
}
inline __format::__chrono_fields __fields(const year_month &date) {
  __format::__chrono_fields fields = chrono::__fields(date.month());
  fields.parts = __format::__chrono_year | __format::__chrono_month;
  fields.year = int(date.year());
  return fields;
}
inline __format::__chrono_fields __fields(const year_month_day &date) {
  __format::__chrono_fields fields;
  __format::__set_date(fields, date);
  // Which may not be a date.
  fields.year = int(date.year());
  fields.month = unsigned(date.month());
  fields.day = unsigned(date.day());
  fields.parts = __format::__chrono_date;
  return fields;
}
inline __format::__chrono_fields __fields(const year_month_day_last &date) {
  return chrono::__fields(year_month_day(date));
}
inline __format::__chrono_fields __fields(const year_month_weekday &date) {
  __format::__chrono_fields fields =
      chrono::__fields(year_month_day(sys_days(date)));
  fields.year = int(date.year());
  fields.month = unsigned(date.month());
  fields.weekday = date.weekday().c_encoding();
  return fields;
}
inline __format::__chrono_fields __fields(const year_month_weekday_last &date) {
  return chrono::__fields(year_month_day(sys_days(date)));
}

// What operator<< writes.
template <class Rep, class Period>
string __text(const duration<Rep, Period> &d) {
  string text;
  if constexpr (is_floating_point_v<Rep>) {
    text = std::format("{:g}", d.count());
  } else {
    text = std::format("{}", d.count());
  }
  return text + __format::__unit_suffix(Period::type::num, Period::type::den);
}
inline string __text(const day &d) {
  string text = __format::__write_chrono(chrono::__fields(d), "%d");
  if (!d.ok()) {
    text = std::format("{:02}", unsigned(d)) + " is not a valid day";
  }
  return text;
}
inline string __text(const month &m) {
  return m.ok() ? __format::__write_chrono(chrono::__fields(m), "%b")
                : std::to_string(unsigned(m)) + " is not a valid month";
}
inline string __text(const year &y) {
  const int n = int(y);
  string text = std::format("{}{:04}", n < 0 ? "-" : "", n < 0 ? -n : n);
  return y.ok() ? text : text + " is not a valid year";
}
inline string __text(const weekday &day) {
  return day.ok()
             ? __format::__write_chrono(chrono::__fields(day), "%a")
             : std::to_string(day.c_encoding()) + " is not a valid weekday";
}
inline string __text(const weekday_indexed &day) {
  const unsigned i = day.index();
  return chrono::__text(day.weekday()) + "[" + std::to_string(i) +
         (i >= 1 && i <= 5 ? "]" : " is not a valid index]");
}
inline string __text(const weekday_last &day) {
  return chrono::__text(day.weekday()) + "[last]";
}
inline string __text(const month_day &date) {
  return chrono::__text(date.month()) + "/" + chrono::__text(date.day());
}
inline string __text(const month_day_last &date) {
  return chrono::__text(date.month()) + "/last";
}
inline string __text(const month_weekday &date) {
  return chrono::__text(date.month()) + "/" +
         chrono::__text(date.weekday_indexed());
}
inline string __text(const month_weekday_last &date) {
  return chrono::__text(date.month()) + "/" +
         chrono::__text(date.weekday_last());
}
inline string __text(const year_month &date) {
  return chrono::__text(date.year()) + "/" + chrono::__text(date.month());
}
inline string __text(const year_month_day &date) {
  const string text = __format::__write_chrono(chrono::__fields(date), "%F");
  return date.ok() ? text : text + " is not a valid date";
}
inline string __text(const year_month_day_last &date) {
  return chrono::__text(date.year()) + "/" +
         chrono::__text(date.month_day_last());
}
inline string __text(const year_month_weekday &date) {
  return chrono::__text(date.year() / date.month()) + "/" +
         chrono::__text(date.weekday_indexed());
}
inline string __text(const year_month_weekday_last &date) {
  return chrono::__text(date.year() / date.month()) + "/" +
         chrono::__text(date.weekday_last());
}
template <class Duration> string __text(const hh_mm_ss<Duration> &time) {
  return __format::__write_chrono(chrono::__fields(time), "%T");
}
template <class Clock, class Duration>
string __text(const time_point<Clock, Duration> &time) {
  if constexpr (is_convertible_v<Duration, days> &&
                (is_same_v<Clock, system_clock> || is_same_v<Clock, local_t>)) {
    return chrono::__text(
        year_month_day(sys_days(chrono::floor<days>(time.time_since_epoch()))));
  } else {
    return __format::__write_chrono(chrono::__fields(time), "%F %T");
  }
}
template <class Duration>
string __text(const __detail::__local_time_fmt<Duration> &time) {
  return chrono::__text(time.time);
}

inline string __text(const sys_info &info) {
  return '[' + chrono::__text(info.begin) + ',' + chrono::__text(info.end) +
         ',' + chrono::__text(hh_mm_ss<seconds>(info.offset)) + ',' +
         chrono::__text(info.save) + ',' + info.abbrev + ']';
}
inline string __text(const local_info &info) {
  if (info.result == local_info::unique) {
    return '[' + chrono::__text(info.first) + ']';
  }
  return string(info.result == local_info::nonexistent ? "[nonexistent"
                                                       : "[ambiguous") +
         " local time between " + chrono::__text(info.first) + " and " +
         chrono::__text(info.second) + ']';
}
template <class Duration, class Zone>
string __text(const zoned_time<Duration, Zone> &time) {
  return __format::__write_chrono(chrono::__fields(time), "%F %T %Z");
}
template <class Duration> string __time_text(const Duration &time) {
  return chrono::__text(local_time<Duration>(time));
}

// Whether a type is a duration of floating-point numbers.
template <class T> constexpr bool __has_fraction = false;
template <class Rep, class Period>
constexpr bool __has_fraction<duration<Rep, Period>> =
    treat_as_floating_point_v<Rep>;

// Whether a type is one that can be written.
template <class T>
concept __has_fields = requires(const T &value) { chrono::__fields(value); };

// Whether operator<< accepts it. The time of a clock has to be a date, or one
// with an exact time of the day.
template <class T> constexpr bool __has_operator = true;
template <class Clock, class Duration>
  requires is_same_v<Clock, system_clock> || is_same_v<Clock, local_t>
constexpr bool __has_operator<time_point<Clock, Duration>> =
    is_convertible_v<Duration, days> ||
    (!treat_as_floating_point_v<typename Duration::rep> &&
     ratio_less_v<typename Duration::period, days::period>);

template <class CharT, class Traits, class Rep, class Period>
basic_ostream<CharT, Traits> &operator<<(basic_ostream<CharT, Traits> &out,
                                         const duration<Rep, Period> &d) {
  basic_ostringstream<CharT, Traits> text;
  text.flags(out.flags());
  text.precision(out.precision());
  text << d.count()
       << __format::__unit_suffix(Period::type::num, Period::type::den);
  return out << text.str();
}
template <class CharT, class Traits, __has_fields T>
  requires __has_operator<T>
basic_ostream<CharT, Traits> &operator<<(basic_ostream<CharT, Traits> &out,
                                         const T &value) {
  const string text = chrono::__text(value);
  return out << basic_string<CharT, Traits>(text.begin(), text.end());
}
} // namespace chrono

template <chrono::__has_fields T, __format::__char CharT>
struct formatter<T, CharT> {
  constexpr auto parse(basic_format_parse_context<CharT> &context) {
    __format::__spec_parser<CharT> parser(context);
    parser.fill_and_align();
    parser.width();
    parser.precision();
    parser.spec.localized = parser.flag('L');
    _M_spec = parser.spec;
    const auto first = parser.first;
    while (!parser.done()) {
      ++parser.first;
    }
    _M_conversions = basic_string_view<CharT>(first, parser.first);
    if (_M_spec.has_precision && !chrono::__has_fraction<T>) {
      std::__throw_format_error("format error: invalid precision for duration");
    }
    return parser.first;
  }
  template <class Out>
  Out format(const T &value, basic_format_context<Out, CharT> &context) const {
    basic_string<CharT> text;
    if (_M_conversions.empty()) {
      const string plain = chrono::__text(value);
      text.append(plain.begin(), plain.end());
    } else {
      const __format::__chrono_fields fields = chrono::__fields(value);
      _M_check(fields.parts);
      text = __format::__write_chrono(fields, _M_conversions);
    }
    return __format::__write_padded(
        basic_string_view<CharT>(text), text.size(), context, _M_spec,
        _M_spec.align ? _M_spec.align : '<', _M_spec.fill);
  }

private:
  void _M_check(int parts) const {
    if (_M_conversions[0] != '%') {
      std::__throw_format_error(
          "chrono format error: no '%' at start of chrono-specs");
    }
    if (_M_conversions.find(CharT('{')) != basic_string_view<CharT>::npos) {
      std::__throw_format_error("chrono format error: '{' in chrono-specs");
    }
    if (_M_spec.has_precision && !(parts & __format::__chrono_duration)) {
      std::__throw_format_error("chrono format error: no '%' at start of "
                                "chrono-specs");
    }
    for (size_t i = 0; i < _M_conversions.size(); ++i) {
      if (_M_conversions[i] != '%') {
        continue;
      }
      ++i;
      char modifier = 0;
      if (i < _M_conversions.size() &&
          (_M_conversions[i] == 'E' || _M_conversions[i] == 'O')) {
        modifier = static_cast<char>(_M_conversions[i]);
        ++i;
      }
      if (i >= _M_conversions.size()) {
        std::__throw_format_error(
            "chrono format error: unescaped '%' in chrono-specs");
      }
      const int needed = __format::__chrono_needs(
          static_cast<char>(_M_conversions[i]), modifier,
          (parts & __format::__chrono_duration) != 0);
      if ((parts & needed) != needed) {
        std::__throw_format_error(
            "chrono format error: format argument does not contain the "
            "information required by the chrono-specs");
      }
    }
  }

  __format::__spec _M_spec;
  basic_string_view<CharT> _M_conversions;
};
} // namespace std
#endif
