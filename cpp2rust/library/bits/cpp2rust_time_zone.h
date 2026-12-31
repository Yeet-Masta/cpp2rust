// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [time.zone]. The time zones are read from the files that zic compiles, which
// also have the rule for the years after those that they list.
#ifndef CPP2RUST_LIBRARY_TIME_ZONE
#define CPP2RUST_LIBRARY_TIME_ZONE

#include <algorithm>
#include <bits/cpp2rust_clocks.h>
#include <cstdio>
#include <cstdlib>
#include <forward_list>
#include <mutex>
#include <sstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <unistd.h>
#include <vector>

// Not a system header, even if one includes it.
# 25 "bits/cpp2rust_time_zone.h"
namespace std {
namespace chrono {
// [time.zone.info]
struct sys_info {
  sys_seconds begin;
  sys_seconds end;
  seconds offset;
  minutes save;
  string abbrev;
};
struct local_info {
  static constexpr int unique = 0;
  static constexpr int nonexistent = 1;
  static constexpr int ambiguous = 2;
  int result;
  sys_info first;
  sys_info second;
};
enum class choose { earliest, latest };

// The text of a time, for the exceptions.
template <class Duration> string __time_text(const Duration &time);

// [time.zone.exception]
class nonexistent_local_time : public runtime_error {
public:
  template <class Duration>
  nonexistent_local_time(const local_time<Duration> &t, const local_info &i)
      : runtime_error(__message(t, i)) {}

private:
  template <class Duration>
  static string __message(const local_time<Duration> &t, const local_info &i) {
    const seconds first = i.first.end.time_since_epoch();
    const seconds second = i.second.begin.time_since_epoch();
    return chrono::__time_text(t.time_since_epoch()) +
           " is in a gap between\n" +
           chrono::__time_text(first + i.first.offset) + ' ' + i.first.abbrev +
           " and\n" + chrono::__time_text(second + i.second.offset) + ' ' +
           i.second.abbrev + " which are both equivalent to\n" +
           chrono::__time_text(first) + " UTC";
  }
};
class ambiguous_local_time : public runtime_error {
public:
  template <class Duration>
  ambiguous_local_time(const local_time<Duration> &t, const local_info &i)
      : runtime_error(__message(t, i)) {}

private:
  template <class Duration>
  static string __message(const local_time<Duration> &t, const local_info &i) {
    const Duration time = t.time_since_epoch();
    const string text = chrono::__time_text(time);
    return text + " is ambiguous.  It could be\n" + text + ' ' +
           i.first.abbrev +
           " == " + chrono::__time_text(time - i.first.offset) + " UTC or\n" +
           text + ' ' + i.second.abbrev +
           " == " + chrono::__time_text(time - i.second.offset) + " UTC";
  }
};

// The rule of a variable TZ for a zone, as in EST5EDT,M3.2.0,M11.1.0.
class __zone_rule {
public:
  struct change {
    char kind = 'M';
    int month = 0;
    int week = 0;
    int day = 0;
    int64_t time = 7200;

    // The seconds from the start of the year.
    int64_t seconds_in(int year) const {
      const sys_days first(chrono::year(year) / January / 1);
      if (kind == 'J') {
        const bool passed = chrono::year(year).is_leap() && day >= 60;
        return (day - (passed ? 0 : 1)) * int64_t(86400) + time;
      }
      if (kind == 'n') {
        return day * int64_t(86400) + time;
      }
      const year_month date =
          chrono::year(year) / chrono::month(static_cast<unsigned>(month));
      const weekday on(static_cast<unsigned>(day));
      const sys_days found =
          week == 5 ? sys_days(date / on[last])
                    : sys_days(date / on[static_cast<unsigned>(week)]);
      return (found - first).count() * int64_t(86400) + time;
    }
  };

  explicit __zone_rule(const string &text) : text_(text) {
    if (text_.empty()) {
      return;
    }
    standard_name = name();
    standard_offset = -time();
    is_valid = true;
    if (at_ == text_.size()) {
      return;
    }
    summer_name = name();
    summer_offset = peek() == ',' ? standard_offset + 3600 : -time();
    has_summer = next(',');
    if (has_summer) {
      start = read_change();
      next(',');
      stop = read_change();
    }
  }

  // What holds at a time.
  sys_info info(int64_t time) const {
    sys_info info;
    info.save = minutes(0);
    if (!has_summer) {
      info.begin = sys_seconds::min();
      info.end = sys_seconds::max();
      info.offset = seconds(standard_offset);
      info.abbrev = standard_name;
      return info;
    }
    const int year = static_cast<int>(
        year_month_day(chrono::floor<days>(sys_seconds(seconds(time)))).year());
    // The changes of the years around it, in order.
    int64_t before = INT64_MIN;
    int64_t after = INT64_MAX;
    bool is_summer = false;
    for (int y = year - 1; y <= year + 1; ++y) {
      const int64_t first =
          sys_days(chrono::year(y) / January / 1).time_since_epoch().count() *
          int64_t(86400);
      const int64_t starts = first + start.seconds_in(y) - standard_offset;
      const int64_t stops = first + stop.seconds_in(y) - summer_offset;
      const bool starts_later = starts > stops;
      for (int i = 0; i < 2; ++i) {
        const bool to_summer = (i == 1) == starts_later;
        const int64_t at = to_summer ? starts : stops;
        if (at <= time) {
          before = at;
          is_summer = to_summer;
        } else if (at < after) {
          after = at;
        }
      }
    }
    info.begin = sys_seconds(seconds(before));
    info.end = sys_seconds(seconds(after));
    info.offset = seconds(is_summer ? summer_offset : standard_offset);
    info.abbrev = is_summer ? summer_name : standard_name;
    if (is_summer) {
      info.save = chrono::duration_cast<minutes>(
          seconds(summer_offset - standard_offset));
    }
    return info;
  }

  bool is_valid = false;
  bool has_summer = false;
  string standard_name;
  string summer_name;
  int64_t standard_offset = 0;
  int64_t summer_offset = 0;
  change start;
  change stop;

private:
  char peek() const { return at_ < text_.size() ? text_[at_] : '\0'; }
  bool next(char c) {
    if (peek() != c) {
      return false;
    }
    ++at_;
    return true;
  }
  string name() {
    string name;
    if (next('<')) {
      while (at_ < text_.size() && !next('>')) {
        name += text_[at_++];
      }
      return name;
    }
    while ((peek() >= 'a' && peek() <= 'z') ||
           (peek() >= 'A' && peek() <= 'Z')) {
      name += text_[at_++];
    }
    return name;
  }
  int number() {
    int n = 0;
    while (peek() >= '0' && peek() <= '9') {
      n = n * 10 + (text_[at_++] - '0');
    }
    return n;
  }
  int64_t time() {
    const bool negative = next('-');
    if (!negative) {
      next('+');
    }
    int64_t seconds = int64_t(number()) * 3600;
    if (next(':')) {
      seconds += number() * 60;
      if (next(':')) {
        seconds += number();
      }
    }
    return negative ? -seconds : seconds;
  }
  change read_change() {
    change c;
    if (next('M')) {
      c.month = number();
      next('.');
      c.week = number();
      next('.');
      c.day = number();
    } else {
      c.kind = next('J') ? 'J' : 'n';
      c.day = number();
    }
    if (next('/')) {
      c.time = time();
    }
    return c;
  }

  string text_;
  size_t at_ = 0;
};

inline const char *__zone_directory() { return "/usr/share/zoneinfo/"; }
inline string __read_file(const string &name) {
  string text;
  FILE *file = fopen(name.c_str(), "rb");
  if (!file) {
    return text;
  }
  vector<char> chars(4096);
  while (size_t n = fread(chars.data(), 1, chars.size(), file)) {
    text.append(chars.data(), n);
  }
  fclose(file);
  return text;
}

// [time.zone.timezone]
class time_zone {
public:
  explicit time_zone(string name) : name_(std::move(name)) {}
  time_zone(time_zone &&) = default;
  time_zone &operator=(time_zone &&) = default;

  string_view name() const noexcept { return name_; }

  template <class Duration>
  sys_info get_info(const sys_time<Duration> &t) const {
    return __info(chrono::floor<seconds>(t).time_since_epoch().count());
  }
  template <class Duration>
  local_info get_info(const local_time<Duration> &t) const {
    const int64_t time = chrono::floor<seconds>(t).time_since_epoch().count();
    local_info result;
    result.result = local_info::unique;
    result.first = __info(time);
    // The offset is that of a time close to it, so that the one before or after
    // may hold instead.
    const sys_seconds local{seconds(time)};
    const auto holds = [&](const sys_info &info) {
      const sys_seconds at = local - info.offset;
      return info.begin <= at && at < info.end;
    };
    sys_info found[3];
    int count = 0;
    sys_info current = __info(time - 86400);
    // The parts of the day around the time.
    while (true) {
      if (holds(current) && count < 3) {
        found[count] = current;
        ++count;
      }
      if (current.end == sys_seconds::max() ||
          current.end > local + seconds(86400)) {
        break;
      }
      sys_info next = __info(current.end.time_since_epoch().count());
      if (count == 0 && local - next.offset < next.begin &&
          local - current.offset >= current.end) {
        result.result = local_info::nonexistent;
        result.first = current;
        result.second = next;
        return result;
      }
      current = next;
    }
    result.first = found[0];
    if (count > 1) {
      result.result = local_info::ambiguous;
      result.second = found[1];
    } else {
      result.second = sys_info{sys_seconds(), sys_seconds(), seconds(0),
                               minutes(0), string()};
    }
    return result;
  }

  template <class Duration>
  sys_time<common_type_t<Duration, seconds>>
  to_sys(const local_time<Duration> &t) const {
    const local_info info = get_info(t);
    if (info.result == local_info::nonexistent) {
      throw nonexistent_local_time(t, info);
    }
    if (info.result == local_info::ambiguous) {
      throw ambiguous_local_time(t, info);
    }
    return sys_time<common_type_t<Duration, seconds>>(t.time_since_epoch() -
                                                      info.first.offset);
  }
  template <class Duration>
  sys_time<common_type_t<Duration, seconds>>
  to_sys(const local_time<Duration> &t, choose which) const {
    const local_info info = get_info(t);
    if (info.result == local_info::nonexistent) {
      return info.first.end;
    }
    const bool latest =
        info.result == local_info::ambiguous && which == choose::latest;
    return sys_time<common_type_t<Duration, seconds>>(
        t.time_since_epoch() -
        (latest ? info.second.offset : info.first.offset));
  }
  template <class Duration>
  local_time<common_type_t<Duration, seconds>>
  to_local(const sys_time<Duration> &t) const {
    return local_time<common_type_t<Duration, seconds>>(t.time_since_epoch() +
                                                        get_info(t).offset);
  }

  friend bool operator==(const time_zone &a, const time_zone &b) noexcept {
    return a.name_ == b.name_;
  }
  friend strong_ordering operator<=>(const time_zone &a,
                                     const time_zone &b) noexcept {
    return a.name_ <=> b.name_;
  }

private:
  struct period {
    int64_t begin;
    int64_t offset;
    int64_t save;
    string name;
  };

  static int64_t __number(const string &data, size_t at, size_t size) {
    const bool negative = (static_cast<unsigned char>(data[at]) & 128) != 0;
    uint64_t n = negative ? ~uint64_t(0) : 0;
    for (size_t i = 0; i < size; ++i) {
      n = n << 8 | static_cast<unsigned char>(data[at + i]);
    }
    return static_cast<int64_t>(n);
  }

  // [RFC 9636]: a part with numbers of 32 bits, one with 64, and a rule.
  void __load() const {
    // Other threads may use the zone too.
    static mutex loading;
    const lock_guard<mutex> lock(loading);
    if (is_loaded_) {
      return;
    }
    is_loaded_ = true;
    const string data = chrono::__read_file(__zone_directory() + name_);
    if (data.size() < 44 || data.substr(0, 4) != "TZif") {
      periods_.push_back(period{INT64_MIN, 0, 0, "UTC"});
      return;
    }
    size_t header = 0;
    size_t width = 4;
    if (data[4] >= '2') {
      header = __end(data, 0, 4);
      width = 8;
    }
    const size_t times = static_cast<size_t>(__number(data, header + 32, 4));
    const size_t types = static_cast<size_t>(__number(data, header + 36, 4));
    const size_t at = header + 44;
    const size_t indexes = at + times * width;
    const size_t records = indexes + times;
    const size_t names = records + types * 6;
    int64_t standard = 0;
    for (size_t i = 0; i <= times; ++i) {
      const size_t type =
          i == 0 ? 0 : static_cast<unsigned char>(data[indexes + i - 1]);
      const size_t record = records + type * 6;
      period p;
      p.begin =
          i == 0 ? INT64_MIN : __number(data, at + (i - 1) * width, width);
      p.offset = __number(data, record, 4);
      const bool is_summer = data[record + 4] != 0;
      if (!is_summer) {
        standard = p.offset;
      }
      if (is_summer) {
        // The file only says that it is summer time, so that the time that it
        // adds is that to the standard time before it or after it.
        p.save = p.offset - standard;
        for (size_t next = i; p.save != 3600 && next < times; ++next) {
          const size_t other =
              records +
              static_cast<unsigned char>(data[indexes + next]) * size_t(6);
          if (data[other + 4] == 0) {
            const int64_t save = p.offset - __number(data, other, 4);
            p.save = save == 3600 || p.save <= 0 ? save : p.save;
            break;
          }
        }
        p.save = p.save <= 0 ? 3600 : p.save;
      } else {
        p.save = 0;
      }
      p.name = string(data.c_str() + names +
                      static_cast<unsigned char>(data[record + 5]));
      // Some only repeat what holds already.
      if (i > 0 && periods_.back().offset == p.offset &&
          periods_.back().save == p.save && periods_.back().name == p.name) {
        continue;
      }
      // Those of a file for old programs start with the smallest number.
      if (i > 0 && p.begin <= -(int64_t(1) << 59)) {
        periods_.back() = p;
        periods_.back().begin = INT64_MIN;
        continue;
      }
      periods_.push_back(p);
    }
    if (width == 8) {
      const size_t rule = __end(data, header, 8) + 1;
      const size_t end = data.find('\n', rule);
      if (rule < data.size() && end != string::npos) {
        rule_ = data.substr(rule, end - rule);
      }
    }
  }
  // The size of a part of the file, with its header.
  static size_t __end(const string &data, size_t header, size_t width) {
    const auto count = [&](size_t i) {
      return static_cast<size_t>(__number(data, header + 20 + i * 4, 4));
    };
    return header + 44 + count(3) * width + count(3) + count(4) * 6 + count(5) +
           count(2) * (width + 4) + count(1) + count(0);
  }

  sys_info __info(int64_t time) const {
    __load();
    size_t i = periods_.size() - 1;
    while (i > 0 && periods_[i].begin > time) {
      --i;
    }
    const period &found = periods_[i];
    if (i + 1 == periods_.size() && !rule_.empty()) {
      const __zone_rule rule(rule_);
      if (rule.has_summer) {
        sys_info info = rule.info(time);
        if (info.begin.time_since_epoch().count() < found.begin) {
          info.begin = sys_seconds(seconds(found.begin));
        }
        return info;
      }
    }
    sys_info info;
    info.begin = found.begin == INT64_MIN ? sys_seconds::min()
                                          : sys_seconds(seconds(found.begin));
    info.end = i + 1 == periods_.size()
                   ? sys_seconds::max()
                   : sys_seconds(seconds(periods_[i + 1].begin));
    info.offset = seconds(found.offset);
    info.save = chrono::duration_cast<minutes>(seconds(found.save));
    info.abbrev = found.name;
    return info;
  }

  string name_;
  mutable bool is_loaded_ = false;
  mutable vector<period> periods_;
  mutable string rule_;
};

// [time.zone.link]
class time_zone_link {
public:
  time_zone_link(string name, string target)
      : name_(std::move(name)), target_(std::move(target)) {}
  time_zone_link(time_zone_link &&) = default;
  time_zone_link &operator=(time_zone_link &&) = default;

  string_view name() const noexcept { return name_; }
  string_view target() const noexcept { return target_; }

  friend bool operator==(const time_zone_link &a,
                         const time_zone_link &b) noexcept {
    return a.name_ == b.name_;
  }
  friend strong_ordering operator<=>(const time_zone_link &a,
                                     const time_zone_link &b) noexcept {
    return a.name_ <=> b.name_;
  }

private:
  string name_;
  string target_;
};

// [time.zone.db]
struct tzdb {
  string version;
  vector<time_zone> zones;
  vector<time_zone_link> links;
  vector<leap_second> leap_seconds;

  const time_zone *locate_zone(string_view name) const {
    if (const time_zone *zone = __find(name)) {
      return zone;
    }
    const auto link = std::lower_bound(
        links.begin(), links.end(), name,
        [](const time_zone_link &a, string_view b) { return a.name() < b; });
    if (link != links.end() && link->name() == name) {
      if (const time_zone *zone = __find(link->target())) {
        return zone;
      }
    }
    throw runtime_error("std::chrono::tzdb: cannot locate zone: " +
                        string(name));
  }
  const time_zone *current_zone() const {
    // The name is that of the file, or in one of its own.
    char target[1024];
    const ssize_t size = readlink("/etc/localtime", target, sizeof(target));
    string name;
    if (size > 0) {
      name = string(target, static_cast<size_t>(size));
      const size_t at = name.find("zoneinfo/");
      name = at == string::npos ? string() : name.substr(at + 9);
    }
    if (name.empty()) {
      name = chrono::__read_file("/etc/timezone");
      name = name.substr(0, name.find_first_of("\n #"));
    }
    return locate_zone(name.empty() ? "UTC" : name);
  }

private:
  const time_zone *__find(string_view name) const {
    const auto zone = std::lower_bound(
        zones.begin(), zones.end(), name,
        [](const time_zone &a, string_view b) { return a.name() < b; });
    return zone != zones.end() && zone->name() == name ? &*zone : nullptr;
  }
};

inline tzdb __load_tzdb() {
  tzdb result;
  result.leap_seconds = __leap_seconds();
  // The source of all zones, which has a line for the name of each.
  const string text =
      chrono::__read_file(string(__zone_directory()) + "tzdata.zi");
  for (size_t begin = 0; begin < text.size();) {
    size_t end = text.find('\n', begin);
    end = end == string::npos ? text.size() : end;
    const size_t first = text.find(' ', begin);
    if (first < end) {
      const size_t second = std::min(text.find(' ', first + 1), end);
      const string word = text.substr(first + 1, second - first - 1);
      if (text[begin] == 'Z') {
        result.zones.push_back(time_zone(word));
      } else if (text[begin] == 'L') {
        const size_t third = std::min(text.find(' ', second + 1), end);
        result.links.push_back(
            time_zone_link(text.substr(second + 1, third - second - 1), word));
      } else if (text[begin] == '#' && word == "version") {
        result.version = text.substr(second + 1, end - second - 1);
      }
    }
    begin = end + 1;
  }
  if (result.zones.empty()) {
    // One for each place, whose name is the third word.
    const string places =
        chrono::__read_file(string(__zone_directory()) + "zone1970.tab");
    for (size_t begin = 0; begin < places.size();) {
      size_t end = places.find('\n', begin);
      end = end == string::npos ? places.size() : end;
      const size_t first = places.find('\t', begin);
      if (places[begin] != '#' && first < end) {
        const size_t second = std::min(places.find('\t', first + 1), end);
        const size_t third = std::min(places.find('\t', second + 1), end);
        result.zones.push_back(
            time_zone(places.substr(second + 1, third - second - 1)));
      }
      begin = end + 1;
    }
    result.zones.push_back(time_zone("Etc/UTC"));
    result.links.push_back(time_zone_link("UTC", "Etc/UTC"));
  }
  std::sort(result.zones.begin(), result.zones.end());
  std::sort(result.links.begin(), result.links.end());
  return result;
}

// [time.zone.db.list]
class tzdb_list {
public:
  typedef forward_list<tzdb>::const_iterator const_iterator;

  tzdb_list() { list_.push_front(chrono::__load_tzdb()); }
  tzdb_list(const tzdb_list &) = delete;
  tzdb_list &operator=(const tzdb_list &) = delete;

  const tzdb &front() const noexcept { return list_.front(); }
  const_iterator begin() const noexcept { return list_.begin(); }
  const_iterator end() const noexcept { return list_.end(); }
  const_iterator cbegin() const noexcept { return list_.begin(); }
  const_iterator cend() const noexcept { return list_.end(); }
  const_iterator erase_after(const_iterator before) {
    return list_.erase_after(before);
  }
  void __push(tzdb added) { list_.push_front(std::move(added)); }

private:
  forward_list<tzdb> list_;
};

inline tzdb_list &get_tzdb_list() {
  static tzdb_list list;
  return list;
}
inline const tzdb &get_tzdb() { return chrono::get_tzdb_list().front(); }
inline string remote_version() {
  const string text =
      chrono::__read_file(string(__zone_directory()) + "tzdata.zi");
  const size_t begin = text.find("version ");
  return begin == string::npos
             ? string()
             : text.substr(begin + 8, text.find('\n') - begin - 8);
}
inline const tzdb &reload_tzdb() {
  tzdb_list &list = chrono::get_tzdb_list();
  if (chrono::remote_version() != list.front().version) {
    list.__push(chrono::__load_tzdb());
  }
  return list.front();
}
inline const time_zone *locate_zone(string_view name) {
  return chrono::get_tzdb().locate_zone(name);
}
inline const time_zone *current_zone() {
  return chrono::get_tzdb().current_zone();
}

// [time.zone.zonedtraits]
template <class Zone> struct zoned_traits {};
template <> struct zoned_traits<const time_zone *> {
  static const time_zone *default_zone() { return chrono::locate_zone("UTC"); }
  static const time_zone *locate_zone(string_view name) {
    return chrono::locate_zone(name);
  }
};

// [time.zone.zonedtime]
template <class Duration, class Zone = const time_zone *> class zoned_time {
  typedef zoned_traits<Zone> traits;

public:
  typedef common_type_t<Duration, seconds> duration;

  zoned_time()
    requires requires { traits::default_zone(); }
      : zone_(traits::default_zone()), time_() {}
  zoned_time(const zoned_time &) = default;
  zoned_time &operator=(const zoned_time &) = default;
  zoned_time(const sys_time<Duration> &t)
    requires requires { traits::default_zone(); }
      : zone_(traits::default_zone()), time_(t) {}
  explicit zoned_time(Zone zone) : zone_(std::move(zone)), time_() {}
  explicit zoned_time(string_view name)
    requires requires { Zone(traits::locate_zone(string_view())); }
      : zone_(traits::locate_zone(name)), time_() {}
  template <class Other>
    requires is_convertible_v<sys_time<Other>, sys_time<Duration>>
  zoned_time(const zoned_time<Other, Zone> &other)
      : zone_(other.get_time_zone()), time_(other.get_sys_time()) {}
  zoned_time(Zone zone, const sys_time<Duration> &t)
      : zone_(std::move(zone)), time_(t) {}
  zoned_time(string_view name, const sys_time<Duration> &t)
    requires requires { Zone(traits::locate_zone(string_view())); }
      : zone_(traits::locate_zone(name)), time_(t) {}
  zoned_time(Zone zone, const local_time<Duration> &t)
    requires is_convertible_v<
                 decltype(declval<Zone &>()->to_sys(local_time<Duration>())),
                 sys_time<duration>>
      : zone_(std::move(zone)), time_(zone_->to_sys(t)) {}
  zoned_time(string_view name, const local_time<Duration> &t)
    requires requires { Zone(traits::locate_zone(string_view())); }
      : zone_(traits::locate_zone(name)), time_(zone_->to_sys(t)) {}
  zoned_time(Zone zone, const local_time<Duration> &t, choose which)
      : zone_(std::move(zone)), time_(zone_->to_sys(t, which)) {}
  zoned_time(string_view name, const local_time<Duration> &t, choose which)
    requires requires { Zone(traits::locate_zone(string_view())); }
      : zone_(traits::locate_zone(name)), time_(zone_->to_sys(t, which)) {}
  template <class Other, class OtherZone>
    requires is_convertible_v<sys_time<Other>, sys_time<Duration>>
  zoned_time(Zone zone, const zoned_time<Other, OtherZone> &other)
      : zone_(std::move(zone)), time_(other.get_sys_time()) {}
  template <class Other, class OtherZone>
    requires is_convertible_v<sys_time<Other>, sys_time<Duration>>
  zoned_time(Zone zone, const zoned_time<Other, OtherZone> &other, choose)
      : zone_(std::move(zone)), time_(other.get_sys_time()) {}
  template <class Other, class OtherZone>
    requires is_convertible_v<sys_time<Other>, sys_time<Duration>> &&
                 requires { Zone(traits::locate_zone(string_view())); }
  zoned_time(string_view name, const zoned_time<Other, OtherZone> &other)
      : zone_(traits::locate_zone(name)), time_(other.get_sys_time()) {}
  template <class Other, class OtherZone>
    requires is_convertible_v<sys_time<Other>, sys_time<Duration>> &&
                 requires { Zone(traits::locate_zone(string_view())); }
  zoned_time(string_view name, const zoned_time<Other, OtherZone> &other,
             choose)
      : zone_(traits::locate_zone(name)), time_(other.get_sys_time()) {}

  zoned_time &operator=(const sys_time<Duration> &t) {
    time_ = t;
    return *this;
  }
  zoned_time &operator=(const local_time<Duration> &t) {
    time_ = zone_->to_sys(t);
    return *this;
  }
  operator sys_time<duration>() const { return get_sys_time(); }
  explicit operator local_time<duration>() const { return get_local_time(); }

  Zone get_time_zone() const { return zone_; }
  local_time<duration> get_local_time() const { return zone_->to_local(time_); }
  sys_time<duration> get_sys_time() const { return time_; }
  sys_info get_info() const { return zone_->get_info(time_); }

private:
  Zone zone_;
  sys_time<duration> time_;
};
typedef zoned_time<seconds> zoned_seconds;

template <class Zone> struct __zone_of {
  typedef Zone type;
};
template <class Zone>
  requires is_convertible_v<Zone, string_view>
struct __zone_of<Zone> {
  typedef const time_zone *type;
};
template <class Zone>
using __zone_of_t = typename __zone_of<remove_cvref_t<Zone>>::type;

zoned_time() -> zoned_time<seconds>;
template <class Duration>
zoned_time(sys_time<Duration>) -> zoned_time<common_type_t<Duration, seconds>>;
template <class Zone>
zoned_time(Zone &&) -> zoned_time<seconds, __zone_of_t<Zone>>;
template <class Zone, class Duration>
zoned_time(Zone &&, sys_time<Duration>)
    -> zoned_time<common_type_t<Duration, seconds>, __zone_of_t<Zone>>;
template <class Zone, class Duration>
zoned_time(Zone &&, local_time<Duration>, choose = choose::earliest)
    -> zoned_time<common_type_t<Duration, seconds>, __zone_of_t<Zone>>;
template <class Duration, class Zone, class Other>
zoned_time(Zone &&, zoned_time<Duration, Other>, choose = choose::earliest)
    -> zoned_time<common_type_t<Duration, seconds>, __zone_of_t<Zone>>;

template <class A, class B, class Zone>
bool operator==(const zoned_time<A, Zone> &a, const zoned_time<B, Zone> &b) {
  return a.get_time_zone() == b.get_time_zone() &&
         a.get_sys_time() == b.get_sys_time();
}
} // namespace chrono
} // namespace std
#endif
