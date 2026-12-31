// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <cstring>
#include <source_location>
#include <string>
#include <vector>
struct Entry {
  std::string text;
  std::source_location where;
};
static std::vector<Entry> entries;
template <class T>
static void note(const T &v,
                 std::source_location l = std::source_location::current()) {
  entries.push_back({std::to_string(v), l});
}
static int line_of(int l = __builtin_LINE()) { return l; }
static const char *caller(const char *f = __builtin_FUNCTION()) { return f; }
static const char *file(const char *f = __builtin_FILE()) {
  const char *s = strrchr(f, '/');
  return s ? s + 1 : f;
}
struct Tracked {
  int line = __builtin_LINE();
  std::source_location at = std::source_location::current();
  Tracked() {}
  Tracked(int) : line(-1) {}
};
struct Agg {
  int v;
  int line = __builtin_LINE();
};
class Error {
public:
  explicit Error(std::string m,
                 std::source_location l = std::source_location::current())
      : m_(std::move(m)), l_(l) {}
  void print() const {
    printf("%s at %u:%u\n", m_.c_str(), (unsigned)l_.line(),
           (unsigned)l_.column());
  }

private:
  std::string m_;
  std::source_location l_;
};
static void fails() { throw Error("bad"); }
static std::source_location global = std::source_location::current();
int main() {
  note(1);
  for (int i = 0; i < 2; ++i)
    note(i * 2.5);
  for (auto &e : entries)
    printf("%s %u\n", e.text.c_str(), (unsigned)e.where.line());
  printf("%d %d %s %s\n", line_of(), line_of(3), caller(), file());
  printf("%d\n", __builtin_LINE());
  Tracked t, u(1);
  printf("%d %u %d %u\n", t.line, (unsigned)t.at.line(), u.line,
         (unsigned)u.at.line());
  Agg a{1};
  printf("%d\n", a.line);
  try {
    fails();
  } catch (const Error &e) {
    e.print();
  }
  std::source_location none;
  printf("[%s] [%s] %u\n", none.file_name(), none.function_name(),
         (unsigned)none.line());
  constexpr auto c = std::source_location::current();
  static_assert(c.line() > 10);
  printf("%u %u\n", (unsigned)c.line(), (unsigned)global.line());
  auto copy = c;
  copy = none;
  printf("%u\n", (unsigned)copy.line());
  auto l = [](std::source_location s = std::source_location::current()) {
    return s.line();
  };
  printf("%u\n", (unsigned)l());
}
