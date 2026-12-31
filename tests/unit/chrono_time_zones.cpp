// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cassert>
#include <chrono>
#include <format>
#include <iostream>
#include <string>

using namespace std::chrono;

// A zone of the program.
struct FixedZone {
  minutes offset;
  std::string name;

  template <class D> auto to_sys(const local_time<D> &t) const {
    return sys_time<std::common_type_t<D, minutes>>(t.time_since_epoch() -
                                                    offset);
  }
  template <class D> auto to_local(const sys_time<D> &t) const {
    return local_time<std::common_type_t<D, minutes>>(t.time_since_epoch() +
                                                      offset);
  }
  template <class D> sys_info get_info(const sys_time<D> &) const {
    return {sys_seconds::min(), sys_seconds::max(), offset, 0min, name};
  }
};

struct Stamp {
  sys_seconds time;
  int n;
  auto operator<=>(const Stamp &) const = default;
};

static void clocks() {
  const auto t = sys_days{2024y / 5 / 6} + 12h + 34min + 56s;
  std::cout << utc_clock::from_sys(t) << ' ' << clock_cast<tai_clock>(t) << ' '
            << clock_cast<gps_clock>(t) << ' ' << clock_cast<file_clock>(t)
            << '\n';
  assert(clock_cast<system_clock>(
             clock_cast<gps_clock>(clock_cast<tai_clock>(t))) == t);
  const auto leap = utc_clock::from_sys(sys_days{2017y / 1 / 1}) - 1s;
  assert(get_leap_second_info(leap).is_leap_second);
  assert(get_leap_second_info(leap).elapsed == 27s);
  assert(!get_leap_second_info(leap + 1s).is_leap_second);
  std::cout << leap << ' ' << leap + 500ms << ' ' << utc_clock::to_sys(leap)
            << ' ' << leap + 1s << '\n';
  std::cout << tai_seconds{} << ' ' << gps_seconds{} << ' ' << utc_seconds{}
            << '\n';
  assert(clock_cast<system_clock>(utc_clock::now()) - system_clock::now() < 9s);
  assert(is_clock_v<tai_clock> && !is_clock_v<int>);

  const Stamp a{t, 2};
  const Stamp b{t + 1s, 1};
  assert(a < b && (a <=> b) < 0 && (3s <=> 3000ms) == 0);
}

static void zones() {
  for (const char *name : {"Europe/Lisbon", "America/New_York", "Asia/Kolkata",
                           "Australia/Sydney", "US/Pacific"}) {
    const time_zone *zone = locate_zone(name);
    for (auto date :
         {2024y / 1 / 15, 2024y / 7 / 15, 1985y / 6 / 1, 2060y / 8 / 1}) {
      const zoned_time time(zone, sys_days{date} + 6h);
      std::cout << time << ' ' << std::format("{:%z %Ez %Z}", time) << '\n';
    }
    std::cout << zone->name() << '\n';
  }

  const time_zone *zone = locate_zone("America/New_York");
  std::cout << zone->get_info(sys_days{2024y / 7 / 1}) << '\n'
            << zone->get_info(sys_days{2050y / 7 / 1}) << '\n';
  const auto gap = local_days{2024y / 3 / 10} + 2h + 30min;
  const auto twice = local_days{2024y / 11 / 3} + 1h + 30min;
  std::cout << zone->get_info(gap) << '\n' << zone->get_info(twice) << '\n';
  try {
    zone->to_sys(gap);
    assert(false);
  } catch (const nonexistent_local_time &e) {
    std::cout << e.what() << '\n';
  }
  try {
    zone->to_sys(twice);
    assert(false);
  } catch (const ambiguous_local_time &e) {
    std::cout << e.what() << '\n';
  }
  std::cout << zone->to_sys(twice, choose::earliest) << ' '
            << zone->to_sys(twice, choose::latest) << ' '
            << zone->to_sys(gap, choose::latest) << '\n';
  try {
    locate_zone("Nowhere/Land");
    assert(false);
  } catch (const std::runtime_error &e) {
    std::cout << e.what() << '\n';
  }
  assert(!current_zone()->name().empty());
  assert(get_tzdb().zones.size() > 100 && !get_tzdb().version.empty());
  assert(&reload_tzdb() == &get_tzdb());
}

static void zoned_times() {
  const zoned_time paris("Europe/Paris", local_days{2024y / 6 / 1} + 9h);
  const zoned_time angeles("America/Los_Angeles", paris);
  assert(paris.get_sys_time() == angeles.get_sys_time());
  std::cout << paris << " = " << angeles << ' ' << angeles.get_local_time()
            << ' ' << paris.get_info().offset << '\n';

  zoned_seconds t;
  std::cout << t << '\n';
  t = sys_days{2000y / 1 / 1};
  std::cout << t << '\n';
  t = local_days{2001y / 1 / 1} + 5s;
  std::cout << std::format("{:%c|%F %T %Z}", t) << '\n';

  const zoned_time a("Asia/Tokyo", local_days{2024y / 5 / 5}, choose::latest);
  const zoned_time b("Asia/Tokyo", sys_days{2024y / 5 / 4} + 15h);
  assert(a == b);

  const FixedZone fixed{90min, "FIX"};
  const zoned_time<minutes, const FixedZone *> f(&fixed,
                                                 sys_days{2024y / 5 / 5} + 23h);
  std::cout << f.get_local_time() << ' ' << f.get_info().abbrev << '\n';
}

int main() {
  clocks();
  zones();
  zoned_times();
  return 0;
}
