// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// What std::get_time and std::time_get have in common.
#ifndef _CPP2RUST_TIME_FIELDS_H
#define _CPP2RUST_TIME_FIELDS_H 1

#include <ctime>

// Not a system header, even if one includes it.
# 13 "bits/cpp2rust_time_fields.h"
namespace std {
// The fields of a tm that depend on more than one conversion of a format.
struct __cpp2rust_time_fields {
  bool has_half = false;
  bool is_afternoon = false;
  bool has_century = false;
  bool has_short_year = false;
  bool has_month = false;
  bool has_day = false;
  bool has_weekday = false;
  bool has_yearday = false;
  // Whether the other fields follow from those of the date.
  bool completes = false;
  char week_kind = 0;
  int week = 0;
  int century = 0;
  int short_year = 0;

  void __add(char kind, tm &time) {
    switch (kind) {
    case 'p':
    case 'r':
      has_half = true;
      is_afternoon = time.tm_hour >= 12;
      break;
    case 'I':
    case 'l':
      if (has_half && is_afternoon) {
        time.tm_hour = time.tm_hour % 12 + 12;
      }
      break;
    case 'C':
      completes = true;
      has_century = true;
      century = (time.tm_year + 1900) / 100;
      if (has_short_year) {
        time.tm_year += short_year;
      }
      break;
    case 'y':
      completes = true;
      has_short_year = true;
      short_year = (time.tm_year + 1900) % 100;
      if (has_century) {
        time.tm_year = century * 100 + short_year - 1900;
      }
      break;
    case 'Y':
      completes = true;
      break;
    case 'b':
    case 'B':
    case 'h':
    case 'm':
      completes = has_month = true;
      break;
    case 'd':
    case 'e':
      completes = has_day = true;
      break;
    case 'a':
    case 'A':
    case 'u':
    case 'w':
      has_weekday = true;
      break;
    case 'j':
      has_yearday = true;
      break;
    case 'U':
    case 'W':
      week_kind = kind;
      break;
    case 'D':
    case 'F':
    case 'c':
    case 'x':
      completes = has_month = has_day = true;
      break;
    default:
      break;
    }
  }
  // Computes the fields that follow from others.
  void __complete(tm &time) {
    long year = time.tm_year + 1900L;
    bool is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    bool has_date = has_month && has_day;
    if (week_kind != 0 && has_weekday && !has_yearday) {
      // The first week starts at the first Sunday, or Monday.
      int start = week_kind == 'U' ? 0 : 1;
      time.tm_yday = (7 + start - __weekday(year, 0)) % 7 + (week - 1) * 7 +
                     (time.tm_wday - start + 7) % 7;
      has_yearday = true;
    } else if (!completes) {
      return;
    }
    if (!has_date && has_yearday) {
      int month = 0;
      int days = time.tm_yday;
      while (month < 11 && days >= __days_of(month, is_leap)) {
        days -= __days_of(month, is_leap);
        ++month;
      }
      if (!has_month) {
        time.tm_mon = month;
      }
      if (!has_day) {
        time.tm_mday = days + 1;
      }
    }
    if (time.tm_mon < 0 || time.tm_mon > 11) {
      return;
    }
    int days = time.tm_mday - 1;
    for (int month = 0; month < time.tm_mon; ++month) {
      days += __days_of(month, is_leap);
    }
    if (!has_weekday) {
      time.tm_wday = __weekday(year, days);
    }
    if (!has_yearday) {
      time.tm_yday = days;
    }
  }
  static int __weekday(long year, int yearday) {
    long before = year + 399;
    return static_cast<int>(
        (before + before / 4 - before / 100 + before / 400 + 1 + yearday) % 7);
  }
  static int __days_of(int month, bool is_leap) {
    return month == 1 ? (is_leap ? 29 : 28)
                      : 31 - static_cast<int>(month == 3 || month == 5 ||
                                              month == 8 || month == 10);
  }
};
} // namespace std

#endif
