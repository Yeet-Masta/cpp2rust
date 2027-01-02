// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Library objects fit in memory that has the sizes that C++ gives them.

#include <any>
#include <complex>
#include <cstdio>
#include <deque>
#include <functional>
#include <future>
#include <list>
#include <map>
#include <memory>
#include <mutex>
#include <optional>
#include <set>
#include <string>
#include <string_view>
#include <thread>
#include <tuple>
#include <unordered_map>
#include <variant>
#include <vector>
template <class T> struct Slot {
  alignas(T) unsigned char buf[sizeof(T)];
  unsigned char guard = 0x5a;
  template <class... A> T &make(A &&...a) {
    return *new (buf) T(std::forward<A>(a)...);
  }
  T &get() { return *reinterpret_cast<T *>(buf); }
  void end() { get().~T(); }
};
template <class T> void check(const char *name) {
  struct W {
    T v;
  };
  Slot<T> s[2];
  s[1].buf[0] = 7;
  s[0].make();
  int ok = s[0].guard == 0x5a && s[1].buf[0] == 7;
  s[0].end();
  printf("%s %d\n", name, ok);
}
#define C(...) check<__VA_ARGS__>(#__VA_ARGS__)
struct Small {
  char a;
  short b;
  int c;
  double d;
};
int main() {
  C(std::string);
  C(std::wstring);
  C(std::vector<int>);
  C(std::vector<bool>);
  C(std::function<void()>);
  C(std::shared_ptr<int>);
  C(std::weak_ptr<int>);
  C(std::unique_ptr<int>);
  C(std::map<int, int>);
  C(std::set<int>);
  C(std::unordered_map<int, int>);
  C(std::optional<int>);
  C(std::optional<std::string>);
  C(std::optional<double>);
  C(std::optional<char>);
  C(std::variant<int, std::string>);
  C(std::variant<char, short>);
  C(std::pair<char, int>);
  C(std::pair<int, std::string>);
  C(std::tuple<char, int, char>);
  C(std::tuple<std::string, int>);
  C(std::deque<int>);
  C(std::list<int>);
  C(std::any);
  C(std::string_view);
  C(std::complex<float>);
  C(std::mutex);
  C(std::thread);
  C(std::future<int>);
  C(std::promise<int>);
  C(std::optional<std::vector<int>>);
  C(Small);
  C(std::array<char, 3>);
  C(std::unique_ptr<int, std::function<void(int *)>>);
  auto cap = [x = 1, y = 2.0] { return x + y; };
  Slot<decltype(cap)> sl[2];
  sl[0].make(cap);
  printf("%g %d\n", sl[0].get()(), sl[0].guard);
  sl[0].end();
  int k = 3;
  auto r = [&k] { return k; };
  Slot<decltype(r)> rl;
  rl.make(r);
  printf("%d %d\n", rl.get()(), rl.guard);
  rl.end();
}
