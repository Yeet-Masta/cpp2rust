// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [time.clock.utc], [time.clock.tai], [time.clock.gps], [time.clock.cast].
#ifndef CPP2RUST_LIBRARY_CLOCKS
#define CPP2RUST_LIBRARY_CLOCKS

#include <bits/chrono.h>
#include <vector>

// Not a system header, even if one includes it.
# 14 "bits/cpp2rust_clocks.h"
namespace std {
namespace chrono {
class utc_clock;
class tai_clock;
class gps_clock;
template <class Duration> using utc_time = time_point<utc_clock, Duration>;
template <class Duration> using tai_time = time_point<tai_clock, Duration>;
template <class Duration> using gps_time = time_point<gps_clock, Duration>;
typedef utc_time<seconds> utc_seconds;
typedef tai_time<seconds> tai_seconds;
typedef gps_time<seconds> gps_seconds;

// [time.zone.leap]
class leap_second {
public:
  constexpr leap_second(sys_seconds date, seconds value)
      : date_(date), value_(value) {}
  constexpr sys_seconds date() const noexcept { return date_; }
  constexpr seconds value() const noexcept { return value_; }

  friend constexpr bool operator==(const leap_second &a,
                                   const leap_second &b) noexcept {
    return a.date_ == b.date_;
  }
  friend constexpr strong_ordering operator<=>(const leap_second &a,
                                               const leap_second &b) noexcept {
    return a.date_ <=> b.date_;
  }
  template <class Duration>
  friend constexpr bool operator==(const leap_second &a,
                                   const sys_time<Duration> &b) noexcept {
    return a.date_ == b;
  }
  template <class Duration>
  friend constexpr auto operator<=>(const leap_second &a,
                                    const sys_time<Duration> &b) noexcept {
    return a.date_ <=> b;
  }

private:
  sys_seconds date_;
  seconds value_;
};

// The days after a leap second, all of which are positive.
inline const vector<leap_second> &__leap_seconds() {
  static const vector<leap_second> leaps = [] {
    vector<leap_second> list;
    for (int day :
         {912,  1096, 1461,  1826,  2191,  2557,  2922,  3287,  3652,
          4199, 4564, 4929,  5660,  6574,  7305,  7670,  8217,  8582,
          8947, 9496, 10043, 10592, 13149, 14245, 15522, 16617, 17167}) {
      list.push_back(leap_second(sys_seconds(days(day)), seconds(1)));
    }
    return list;
  }();
  return leaps;
}

// [time.clock.utc]
class utc_clock {
public:
  typedef system_clock::rep rep;
  typedef system_clock::period period;
  typedef chrono::duration<rep, period> duration;
  typedef chrono::time_point<utc_clock> time_point;
  static constexpr bool is_steady = false;

  static time_point now() { return from_sys(system_clock::now()); }

  template <class Duration>
  static sys_time<common_type_t<Duration, seconds>>
  to_sys(const utc_time<Duration> &t);
  template <class Duration>
  static utc_time<common_type_t<Duration, seconds>>
  from_sys(const sys_time<Duration> &t) {
    seconds elapsed(0);
    for (const leap_second &leap : __leap_seconds()) {
      if (t < leap) {
        break;
      }
      ++elapsed;
    }
    return utc_time<common_type_t<Duration, seconds>>(t.time_since_epoch() +
                                                      elapsed);
  }
};

struct leap_second_info {
  bool is_leap_second;
  seconds elapsed;
};
template <class Duration>
leap_second_info get_leap_second_info(const utc_time<Duration> &t) {
  leap_second_info info{false, seconds(0)};
  const seconds time = chrono::floor<seconds>(t.time_since_epoch());
  for (const leap_second &leap : __leap_seconds()) {
    // The leap second is the last one before the date.
    const seconds begin = leap.date().time_since_epoch() + info.elapsed;
    if (time < begin) {
      break;
    }
    ++info.elapsed;
    if (time == begin) {
      info.is_leap_second = true;
      break;
    }
  }
  return info;
}
template <class Duration>
sys_time<common_type_t<Duration, seconds>>
utc_clock::to_sys(const utc_time<Duration> &t) {
  typedef common_type_t<Duration, seconds> Common;
  const leap_second_info info = chrono::get_leap_second_info(t);
  sys_time<Common> result(t.time_since_epoch() - info.elapsed);
  if (info.is_leap_second) {
    // The last time before the leap second.
    result = chrono::floor<seconds>(result) + seconds(1) - Common(1);
  }
  return result;
}

// [time.clock.tai]. Its epoch is that of 1958, 10 seconds ahead of UTC.
class tai_clock {
public:
  typedef system_clock::rep rep;
  typedef system_clock::period period;
  typedef chrono::duration<rep, period> duration;
  typedef chrono::time_point<tai_clock> time_point;
  static constexpr bool is_steady = false;

  static time_point now() { return from_utc(utc_clock::now()); }

  template <class Duration>
  static utc_time<common_type_t<Duration, seconds>>
  to_utc(const tai_time<Duration> &t) {
    return utc_time<common_type_t<Duration, seconds>>(t.time_since_epoch() -
                                                      __offset);
  }
  template <class Duration>
  static tai_time<common_type_t<Duration, seconds>>
  from_utc(const utc_time<Duration> &t) {
    return tai_time<common_type_t<Duration, seconds>>(t.time_since_epoch() +
                                                      __offset);
  }

private:
  static constexpr seconds __offset{4383 * 86400 + 10};
};

// [time.clock.gps]. Its epoch is the first Sunday of 1980.
class gps_clock {
public:
  typedef system_clock::rep rep;
  typedef system_clock::period period;
  typedef chrono::duration<rep, period> duration;
  typedef chrono::time_point<gps_clock> time_point;
  static constexpr bool is_steady = false;

  static time_point now() { return from_utc(utc_clock::now()); }

  template <class Duration>
  static utc_time<common_type_t<Duration, seconds>>
  to_utc(const gps_time<Duration> &t) {
    return utc_time<common_type_t<Duration, seconds>>(t.time_since_epoch() +
                                                      __offset);
  }
  template <class Duration>
  static gps_time<common_type_t<Duration, seconds>>
  from_utc(const utc_time<Duration> &t) {
    return gps_time<common_type_t<Duration, seconds>>(t.time_since_epoch() -
                                                      __offset);
  }

private:
  static constexpr seconds __offset{3657 * 86400 + 9};
};

// [time.clock.cast.id]
template <class To, class From> struct clock_time_conversion {};
template <class Clock> struct clock_time_conversion<Clock, Clock> {
  template <class Duration>
  time_point<Clock, Duration>
  operator()(const time_point<Clock, Duration> &t) const {
    return t;
  }
};
template <> struct clock_time_conversion<system_clock, system_clock> {
  template <class Duration>
  sys_time<Duration> operator()(const sys_time<Duration> &t) const {
    return t;
  }
};
template <> struct clock_time_conversion<utc_clock, utc_clock> {
  template <class Duration>
  utc_time<Duration> operator()(const utc_time<Duration> &t) const {
    return t;
  }
};
template <> struct clock_time_conversion<utc_clock, system_clock> {
  template <class Duration> auto operator()(const sys_time<Duration> &t) const {
    return utc_clock::from_sys(t);
  }
};
template <> struct clock_time_conversion<system_clock, utc_clock> {
  template <class Duration> auto operator()(const utc_time<Duration> &t) const {
    return utc_clock::to_sys(t);
  }
};

template <class Clock, class Duration>
concept __to_sys =
    requires(const time_point<Clock, Duration> &t) { Clock::to_sys(t); };
template <class Clock, class Duration>
concept __from_sys =
    requires(const sys_time<Duration> &t) { Clock::from_sys(t); };
template <class Clock, class Duration>
concept __to_utc =
    requires(const time_point<Clock, Duration> &t) { Clock::to_utc(t); };
template <class Clock, class Duration>
concept __from_utc =
    requires(const utc_time<Duration> &t) { Clock::from_utc(t); };

template <class Clock> struct clock_time_conversion<system_clock, Clock> {
  template <class Duration>
    requires __to_sys<Clock, Duration>
  auto operator()(const time_point<Clock, Duration> &t) const {
    return Clock::to_sys(t);
  }
};
template <class Clock> struct clock_time_conversion<Clock, system_clock> {
  template <class Duration>
    requires __from_sys<Clock, Duration>
  auto operator()(const sys_time<Duration> &t) const {
    return Clock::from_sys(t);
  }
};
template <class Clock> struct clock_time_conversion<utc_clock, Clock> {
  template <class Duration>
    requires __to_utc<Clock, Duration>
  auto operator()(const time_point<Clock, Duration> &t) const {
    return Clock::to_utc(t);
  }
};
template <class Clock> struct clock_time_conversion<Clock, utc_clock> {
  template <class Duration>
    requires __from_utc<Clock, Duration>
  auto operator()(const utc_time<Duration> &t) const {
    return Clock::from_utc(t);
  }
};

// [time.clock.cast.fn]. The shortest way: directly, through one of the two
// clocks, or through both.
template <class To, class From, class Duration>
concept __converts = requires(const time_point<From, Duration> &t) {
  clock_time_conversion<To, From>{}(t);
};
template <class To, class Middle, class From, class Duration>
concept __converts_through = requires(const time_point<From, Duration> &t) {
  clock_time_conversion<To, Middle>{}(clock_time_conversion<Middle, From>{}(t));
};
template <class To, class From, class Duration>
auto clock_cast(const time_point<From, Duration> &t) {
  if constexpr (__converts<To, From, Duration>) {
    return clock_time_conversion<To, From>{}(t);
  } else if constexpr (__converts_through<To, system_clock, From, Duration>) {
    return clock_time_conversion<To, system_clock>{}(
        clock_time_conversion<system_clock, From>{}(t));
  } else if constexpr (__converts_through<To, utc_clock, From, Duration>) {
    return clock_time_conversion<To, utc_clock>{}(
        clock_time_conversion<utc_clock, From>{}(t));
  } else if constexpr (__converts<system_clock, From, Duration>) {
    return clock_time_conversion<To, utc_clock>{}(
        utc_clock::from_sys(clock_time_conversion<system_clock, From>{}(t)));
  } else {
    return clock_time_conversion<To, system_clock>{}(
        utc_clock::to_sys(clock_time_conversion<utc_clock, From>{}(t)));
  }
}
} // namespace chrono
} // namespace std
#endif
