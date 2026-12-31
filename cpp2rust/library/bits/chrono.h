// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [time]: durations, points in time and clocks. The calendar is in <chrono>.
#ifndef _GLIBCXX_CHRONO_H
#define _GLIBCXX_CHRONO_H 1

#if __cplusplus >= 201103L
#include <ctime>
#include <limits>
#include <ratio>
#include <time.h>
#include <type_traits>
#if __cplusplus >= 202002L
#include <compare>
#endif

// Not a system header, even if one includes it.
# 21 "bits/chrono.h"
namespace std {
#if __cplusplus >= 201703L
namespace filesystem {
struct __file_clock;
}
#endif

namespace chrono {
template <class Rep, class Period = ratio<1>> class duration;
template <class Clock, class Duration = typename Clock::duration>
class time_point;
} // namespace chrono

template <class R1, class P1, class R2, class P2>
struct common_type<chrono::duration<R1, P1>, chrono::duration<R2, P2>> {
private:
  static constexpr intmax_t num = __static_gcd<P1::num, P2::num>::value;
  static constexpr intmax_t den = __static_gcd<P1::den, P2::den>::value;

public:
  typedef chrono::duration<typename common_type<R1, R2>::type,
                           typename ratio<num, P1::den / den * P2::den>::type>
      type;
};
template <class Rep, class Period>
struct common_type<chrono::duration<Rep, Period>,
                   chrono::duration<Rep, Period>> {
  typedef chrono::duration<typename common_type<Rep>::type,
                           typename Period::type>
      type;
};
template <class Rep, class Period>
struct common_type<chrono::duration<Rep, Period>> {
  typedef chrono::duration<typename common_type<Rep>::type,
                           typename Period::type>
      type;
};
template <class Clock, class D1, class D2>
struct common_type<chrono::time_point<Clock, D1>,
                   chrono::time_point<Clock, D2>> {
  typedef chrono::time_point<Clock, typename common_type<D1, D2>::type> type;
};
template <class Clock, class Duration>
struct common_type<chrono::time_point<Clock, Duration>,
                   chrono::time_point<Clock, Duration>> {
  typedef chrono::time_point<Clock, Duration> type;
};
template <class Clock, class Duration>
struct common_type<chrono::time_point<Clock, Duration>> {
  typedef chrono::time_point<Clock, Duration> type;
};

namespace chrono {
template <class T> struct __is_duration : false_type {};
template <class Rep, class Period>
struct __is_duration<duration<Rep, Period>> : true_type {};

template <class T> struct __is_ratio : false_type {};
template <intmax_t Num, intmax_t Den>
struct __is_ratio<ratio<Num, Den>> : true_type {};

template <class Rep> struct treat_as_floating_point : is_floating_point<Rep> {};
#if __cplusplus >= 201703L
template <class Rep>
inline constexpr bool treat_as_floating_point_v =
    treat_as_floating_point<Rep>::value;
#endif

template <class Rep> struct duration_values {
  static constexpr Rep zero() noexcept { return Rep(0); }
  static constexpr Rep max() noexcept { return numeric_limits<Rep>::max(); }
  static constexpr Rep min() noexcept { return numeric_limits<Rep>::lowest(); }
};

template <class To, class Rep, class Period>
constexpr __enable_if_t<__is_duration<To>::value, To>
duration_cast(const duration<Rep, Period> &d) {
  typedef typename ratio_divide<Period, typename To::period>::type factor;
  typedef typename common_type<typename To::rep, Rep, intmax_t>::type common;
  return To(static_cast<typename To::rep>(
      factor::den == 1
          ? static_cast<common>(d.count()) * static_cast<common>(factor::num)
      : factor::num == 1
          ? static_cast<common>(d.count()) / static_cast<common>(factor::den)
          : static_cast<common>(d.count()) * static_cast<common>(factor::num) /
                static_cast<common>(factor::den)));
}

template <class Rep, class Period> class duration {
public:
  typedef Rep rep;
  typedef typename Period::type period;

  constexpr duration() = default;
  duration(const duration &) = default;
  duration &operator=(const duration &) = default;
  template <class R,
            class = __enable_if_t<is_convertible<const R &, Rep>::value &&
                                  (treat_as_floating_point<Rep>::value ||
                                   !treat_as_floating_point<R>::value)>>
  constexpr explicit duration(const R &count)
      : count_(static_cast<Rep>(count)) {}
  template <class R, class P,
            class = __enable_if_t<is_convertible<const R &, Rep>::value &&
                                  (treat_as_floating_point<Rep>::value ||
                                   (ratio_divide<P, period>::den == 1 &&
                                    !treat_as_floating_point<R>::value))>>
  constexpr duration(const duration<R, P> &other)
      : count_(chrono::duration_cast<duration>(other).count()) {}

  constexpr Rep count() const { return count_; }
  constexpr duration<typename common_type<Rep>::type, period>
  operator+() const {
    return duration<typename common_type<Rep>::type, period>(count_);
  }
  constexpr duration<typename common_type<Rep>::type, period>
  operator-() const {
    return duration<typename common_type<Rep>::type, period>(-count_);
  }
  _GLIBCXX14_CONSTEXPR duration &operator++() {
    ++count_;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR duration operator++(int) { return duration(count_++); }
  _GLIBCXX14_CONSTEXPR duration &operator--() {
    --count_;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR duration operator--(int) { return duration(count_--); }
  _GLIBCXX14_CONSTEXPR duration &operator+=(const duration &other) {
    count_ += other.count_;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR duration &operator-=(const duration &other) {
    count_ -= other.count_;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR duration &operator*=(const Rep &n) {
    count_ *= n;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR duration &operator/=(const Rep &n) {
    count_ /= n;
    return *this;
  }
  template <class R = Rep>
  constexpr __enable_if_t<!treat_as_floating_point<R>::value, duration &>
  operator%=(const Rep &n) {
    count_ %= n;
    return *this;
  }
  template <class R = Rep>
  constexpr __enable_if_t<!treat_as_floating_point<R>::value, duration &>
  operator%=(const duration &other) {
    count_ %= other.count_;
    return *this;
  }

  static constexpr duration zero() noexcept {
    return duration(duration_values<Rep>::zero());
  }
  static constexpr duration min() noexcept {
    return duration(duration_values<Rep>::min());
  }
  static constexpr duration max() noexcept {
    return duration(duration_values<Rep>::max());
  }

private:
  Rep count_;
};

template <class R1, class P1, class R2, class P2>
constexpr typename common_type<duration<R1, P1>, duration<R2, P2>>::type
operator+(const duration<R1, P1> &a, const duration<R2, P2> &b) {
  typedef typename common_type<duration<R1, P1>, duration<R2, P2>>::type D;
  return D(D(a).count() + D(b).count());
}
template <class R1, class P1, class R2, class P2>
constexpr typename common_type<duration<R1, P1>, duration<R2, P2>>::type
operator-(const duration<R1, P1> &a, const duration<R2, P2> &b) {
  typedef typename common_type<duration<R1, P1>, duration<R2, P2>>::type D;
  return D(D(a).count() - D(b).count());
}
template <class R1, class P, class R2,
          class = __enable_if_t<!__is_duration<R2>::value>>
constexpr duration<typename common_type<R1, R2>::type, P>
operator*(const duration<R1, P> &d, const R2 &n) {
  typedef typename common_type<R1, R2>::type C;
  return duration<C, P>(static_cast<C>(d.count()) * static_cast<C>(n));
}
template <class R1, class R2, class P,
          class = __enable_if_t<!__is_duration<R1>::value>>
constexpr duration<typename common_type<R1, R2>::type, P>
operator*(const R1 &n, const duration<R2, P> &d) {
  return d * n;
}
template <class R1, class P, class R2,
          class = __enable_if_t<!__is_duration<R2>::value>>
constexpr duration<typename common_type<R1, R2>::type, P>
operator/(const duration<R1, P> &d, const R2 &n) {
  typedef typename common_type<R1, R2>::type C;
  return duration<C, P>(static_cast<C>(d.count()) / static_cast<C>(n));
}
template <class R1, class P1, class R2, class P2>
constexpr typename common_type<R1, R2>::type
operator/(const duration<R1, P1> &a, const duration<R2, P2> &b) {
  typedef typename common_type<duration<R1, P1>, duration<R2, P2>>::type D;
  return D(a).count() / D(b).count();
}
template <class R1, class P, class R2,
          class = __enable_if_t<!__is_duration<R2>::value>>
constexpr duration<typename common_type<R1, R2>::type, P>
operator%(const duration<R1, P> &d, const R2 &n) {
  typedef typename common_type<R1, R2>::type C;
  return duration<C, P>(static_cast<C>(d.count()) % static_cast<C>(n));
}
template <class R1, class P1, class R2, class P2>
constexpr typename common_type<duration<R1, P1>, duration<R2, P2>>::type
operator%(const duration<R1, P1> &a, const duration<R2, P2> &b) {
  typedef typename common_type<duration<R1, P1>, duration<R2, P2>>::type D;
  return D(D(a).count() % D(b).count());
}

template <class R1, class P1, class R2, class P2>
constexpr bool operator==(const duration<R1, P1> &a,
                          const duration<R2, P2> &b) {
  typedef typename common_type<duration<R1, P1>, duration<R2, P2>>::type D;
  return D(a).count() == D(b).count();
}
template <class R1, class P1, class R2, class P2>
constexpr bool operator<(const duration<R1, P1> &a, const duration<R2, P2> &b) {
  typedef typename common_type<duration<R1, P1>, duration<R2, P2>>::type D;
  return D(a).count() < D(b).count();
}
template <class R1, class P1, class R2, class P2>
constexpr bool operator!=(const duration<R1, P1> &a,
                          const duration<R2, P2> &b) {
  return !(a == b);
}
template <class R1, class P1, class R2, class P2>
constexpr bool operator>(const duration<R1, P1> &a, const duration<R2, P2> &b) {
  return b < a;
}
template <class R1, class P1, class R2, class P2>
constexpr bool operator<=(const duration<R1, P1> &a,
                          const duration<R2, P2> &b) {
  return !(b < a);
}
template <class R1, class P1, class R2, class P2>
constexpr bool operator>=(const duration<R1, P1> &a,
                          const duration<R2, P2> &b) {
  return !(a < b);
}
#if __cplusplus >= 202002L
template <class R1, class P1, class R2, class P2>
  requires three_way_comparable<common_type_t<R1, R2>>
constexpr auto operator<=>(const duration<R1, P1> &a,
                           const duration<R2, P2> &b) {
  typedef common_type_t<duration<R1, P1>, duration<R2, P2>> Common;
  return Common(a).count() <=> Common(b).count();
}
#endif

typedef duration<int64_t, nano> nanoseconds;
typedef duration<int64_t, micro> microseconds;
typedef duration<int64_t, milli> milliseconds;
typedef duration<int64_t> seconds;
typedef duration<int64_t, ratio<60>> minutes;
typedef duration<int64_t, ratio<3600>> hours;
#if __cplusplus >= 202002L
typedef duration<int64_t, ratio<86400>> days;
typedef duration<int64_t, ratio<604800>> weeks;
typedef duration<int64_t, ratio<31556952>> years;
typedef duration<int64_t, ratio<2629746>> months;
#endif

namespace __detail {
// Rounds up, for the waits of the library.
template <class To, class Rep, class Period>
constexpr To ceil(const duration<Rep, Period> &d) {
  To t = chrono::duration_cast<To>(d);
  if (t < d) {
    return To(t.count() + 1);
  }
  return t;
}
} // namespace __detail

#if __cplusplus >= 201703L
template <class To, class Rep, class Period>
constexpr __enable_if_t<__is_duration<To>::value, To>
floor(const duration<Rep, Period> &d) {
  To t = chrono::duration_cast<To>(d);
  if (t > d) {
    return To(t.count() - 1);
  }
  return t;
}
template <class To, class Rep, class Period>
constexpr __enable_if_t<__is_duration<To>::value, To>
ceil(const duration<Rep, Period> &d) {
  return __detail::ceil<To>(d);
}
template <class To, class Rep, class Period>
constexpr __enable_if_t<__is_duration<To>::value, To>
round(const duration<Rep, Period> &d) {
  To below = chrono::floor<To>(d);
  To above = To(below.count() + 1);
  auto to_below = d - below;
  auto to_above = above - d;
  if (to_below == to_above) {
    return below.count() % 2 == 0 ? below : above;
  }
  return to_below < to_above ? below : above;
}
template <class Rep, class Period>
constexpr duration<Rep, Period> abs(duration<Rep, Period> d) {
  return d >= d.zero() ? d : duration<Rep, Period>(-d.count());
}
#endif

template <class Clock, class Duration> class time_point {
public:
  typedef Clock clock;
  typedef Duration duration;
  typedef typename duration::rep rep;
  typedef typename duration::period period;

  constexpr time_point() : since_epoch_(duration::zero()) {}
  constexpr explicit time_point(const duration &d) : since_epoch_(d) {}
  template <class D, class = __enable_if_t<is_convertible<D, Duration>::value>>
  constexpr time_point(const time_point<Clock, D> &other)
      : since_epoch_(other.time_since_epoch()) {}

  constexpr duration time_since_epoch() const { return since_epoch_; }
  _GLIBCXX14_CONSTEXPR time_point &operator++() {
    ++since_epoch_;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR time_point &operator--() {
    --since_epoch_;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR time_point &operator+=(const duration &d) {
    since_epoch_ += d;
    return *this;
  }
  _GLIBCXX14_CONSTEXPR time_point &operator-=(const duration &d) {
    since_epoch_ -= d;
    return *this;
  }
  static constexpr time_point min() noexcept {
    return time_point(duration::min());
  }
  static constexpr time_point max() noexcept {
    return time_point(duration::max());
  }

private:
  duration since_epoch_;
};

template <class To, class Clock, class Duration>
constexpr __enable_if_t<__is_duration<To>::value, time_point<Clock, To>>
time_point_cast(const time_point<Clock, Duration> &t) {
  return time_point<Clock, To>(chrono::duration_cast<To>(t.time_since_epoch()));
}
#if __cplusplus >= 201703L
template <class To, class Clock, class Duration>
constexpr __enable_if_t<__is_duration<To>::value, time_point<Clock, To>>
floor(const time_point<Clock, Duration> &t) {
  return time_point<Clock, To>(chrono::floor<To>(t.time_since_epoch()));
}
template <class To, class Clock, class Duration>
constexpr __enable_if_t<__is_duration<To>::value, time_point<Clock, To>>
ceil(const time_point<Clock, Duration> &t) {
  return time_point<Clock, To>(chrono::ceil<To>(t.time_since_epoch()));
}
template <class To, class Clock, class Duration>
constexpr __enable_if_t<__is_duration<To>::value, time_point<Clock, To>>
round(const time_point<Clock, Duration> &t) {
  return time_point<Clock, To>(chrono::round<To>(t.time_since_epoch()));
}
#endif

template <class Clock, class D1, class R2, class P2>
constexpr time_point<Clock, typename common_type<D1, duration<R2, P2>>::type>
operator+(const time_point<Clock, D1> &t, const duration<R2, P2> &d) {
  typedef typename common_type<D1, duration<R2, P2>>::type D;
  return time_point<Clock, D>(t.time_since_epoch() + d);
}
template <class R1, class P1, class Clock, class D2>
constexpr time_point<Clock, typename common_type<duration<R1, P1>, D2>::type>
operator+(const duration<R1, P1> &d, const time_point<Clock, D2> &t) {
  return t + d;
}
template <class Clock, class D1, class R2, class P2>
constexpr time_point<Clock, typename common_type<D1, duration<R2, P2>>::type>
operator-(const time_point<Clock, D1> &t, const duration<R2, P2> &d) {
  typedef typename common_type<D1, duration<R2, P2>>::type D;
  return time_point<Clock, D>(t.time_since_epoch() - d);
}
template <class Clock, class D1, class D2>
constexpr typename common_type<D1, D2>::type
operator-(const time_point<Clock, D1> &a, const time_point<Clock, D2> &b) {
  return a.time_since_epoch() - b.time_since_epoch();
}
template <class Clock, class D1, class D2>
constexpr bool operator==(const time_point<Clock, D1> &a,
                          const time_point<Clock, D2> &b) {
  return a.time_since_epoch() == b.time_since_epoch();
}
template <class Clock, class D1, class D2>
constexpr bool operator!=(const time_point<Clock, D1> &a,
                          const time_point<Clock, D2> &b) {
  return a.time_since_epoch() != b.time_since_epoch();
}
template <class Clock, class D1, class D2>
constexpr bool operator<(const time_point<Clock, D1> &a,
                         const time_point<Clock, D2> &b) {
  return a.time_since_epoch() < b.time_since_epoch();
}
template <class Clock, class D1, class D2>
constexpr bool operator<=(const time_point<Clock, D1> &a,
                          const time_point<Clock, D2> &b) {
  return a.time_since_epoch() <= b.time_since_epoch();
}
template <class Clock, class D1, class D2>
constexpr bool operator>(const time_point<Clock, D1> &a,
                         const time_point<Clock, D2> &b) {
  return a.time_since_epoch() > b.time_since_epoch();
}
template <class Clock, class D1, class D2>
constexpr bool operator>=(const time_point<Clock, D1> &a,
                          const time_point<Clock, D2> &b) {
  return a.time_since_epoch() >= b.time_since_epoch();
}
#if __cplusplus >= 202002L
template <class Clock, class D1, three_way_comparable_with<D1> D2>
constexpr auto operator<=>(const time_point<Clock, D1> &a,
                           const time_point<Clock, D2> &b) {
  return a.time_since_epoch() <=> b.time_since_epoch();
}
#endif

inline nanoseconds __read_clock(clockid_t id) {
  struct timespec time;
  clock_gettime(id, &time);
  return nanoseconds(static_cast<int64_t>(time.tv_sec) * 1000000000 +
                     time.tv_nsec);
}

inline namespace _V2 {
struct system_clock {
  typedef nanoseconds duration;
  typedef duration::rep rep;
  typedef duration::period period;
  typedef chrono::time_point<system_clock, duration> time_point;
  static constexpr bool is_steady = false;
  static time_point now() noexcept {
    return time_point(__read_clock(CLOCK_REALTIME));
  }
  static time_t to_time_t(const time_point &t) noexcept {
    return static_cast<time_t>(
        chrono::duration_cast<seconds>(t.time_since_epoch()).count());
  }
  static time_point from_time_t(time_t t) noexcept {
    return time_point(seconds(t));
  }
};

struct steady_clock {
  typedef nanoseconds duration;
  typedef duration::rep rep;
  typedef duration::period period;
  typedef chrono::time_point<steady_clock, duration> time_point;
  static constexpr bool is_steady = true;
  static time_point now() noexcept {
    return time_point(__read_clock(CLOCK_MONOTONIC));
  }
};

typedef system_clock high_resolution_clock;
} // namespace _V2

#if __cplusplus >= 202002L
template <class Duration> using sys_time = time_point<system_clock, Duration>;
typedef sys_time<seconds> sys_seconds;
typedef sys_time<days> sys_days;
typedef filesystem::__file_clock file_clock;
template <class Duration> using file_time = time_point<file_clock, Duration>;

template <class T> struct is_clock : false_type {};
template <class T>
  requires requires {
    typename T::rep;
    typename T::period;
    typename T::duration;
    typename T::time_point;
    T::is_steady;
    T::now();
  }
struct is_clock<T> : true_type {};
template <class T> inline constexpr bool is_clock_v = is_clock<T>::value;
#endif
} // namespace chrono

#if __cplusplus >= 201703L
namespace filesystem {
// Its epoch is 2174-01-01 00:00:00 UTC, in libstdc++.
struct __file_clock {
  typedef chrono::nanoseconds duration;
  typedef duration::rep rep;
  typedef duration::period period;
  typedef chrono::time_point<__file_clock> time_point;
  static constexpr bool is_steady = false;
  static time_point now() noexcept {
    return from_sys(chrono::system_clock::now());
  }
  template <class D>
  static chrono::time_point<__file_clock,
                            typename common_type<D, chrono::seconds>::type>
  from_sys(const chrono::time_point<chrono::system_clock, D> &t) noexcept {
    typedef typename common_type<D, chrono::seconds>::type C;
    return chrono::time_point<__file_clock, C>(t.time_since_epoch() -
                                               chrono::seconds(6437664000));
  }
  template <class D>
  static chrono::time_point<chrono::system_clock,
                            typename common_type<D, chrono::seconds>::type>
  to_sys(const chrono::time_point<__file_clock, D> &t) noexcept {
    typedef typename common_type<D, chrono::seconds>::type C;
    return chrono::time_point<chrono::system_clock, C>(
        t.time_since_epoch() + chrono::seconds(6437664000));
  }
};
} // namespace filesystem
#endif

#if __cplusplus >= 201402L
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wuser-defined-literals"
inline namespace literals {
inline namespace chrono_literals {
constexpr chrono::hours operator""h(unsigned long long n) {
  return chrono::hours(static_cast<int64_t>(n));
}
constexpr chrono::duration<long double, ratio<3600>>
operator""h(long double n) {
  return chrono::duration<long double, ratio<3600>>(n);
}
constexpr chrono::minutes operator""min(unsigned long long n) {
  return chrono::minutes(static_cast<int64_t>(n));
}
constexpr chrono::duration<long double, ratio<60>>
operator""min(long double n) {
  return chrono::duration<long double, ratio<60>>(n);
}
constexpr chrono::seconds operator""s(unsigned long long n) {
  return chrono::seconds(static_cast<int64_t>(n));
}
constexpr chrono::duration<long double, ratio<1>> operator""s(long double n) {
  return chrono::duration<long double, ratio<1>>(n);
}
constexpr chrono::milliseconds operator""ms(unsigned long long n) {
  return chrono::milliseconds(static_cast<int64_t>(n));
}
constexpr chrono::duration<long double, milli> operator""ms(long double n) {
  return chrono::duration<long double, milli>(n);
}
constexpr chrono::microseconds operator""us(unsigned long long n) {
  return chrono::microseconds(static_cast<int64_t>(n));
}
constexpr chrono::duration<long double, micro> operator""us(long double n) {
  return chrono::duration<long double, micro>(n);
}
constexpr chrono::nanoseconds operator""ns(unsigned long long n) {
  return chrono::nanoseconds(static_cast<int64_t>(n));
}
constexpr chrono::duration<long double, nano> operator""ns(long double n) {
  return chrono::duration<long double, nano>(n);
}
} // namespace chrono_literals
} // namespace literals
#pragma GCC diagnostic pop

namespace chrono {
using namespace literals::chrono_literals;
} // namespace chrono
#endif
} // namespace std
#endif
#endif
