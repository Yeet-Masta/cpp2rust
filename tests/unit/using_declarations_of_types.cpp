// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// size_t is std::size_t, and both have rules.

#include <cstdint>
#include <cstdio>
#include <map>
#include <string>
#include <utility>
#include <vector>
using std::map;
using std::ptrdiff_t;
using std::size_t;
using std::string;
using std::vector;
namespace n {
using std::pair;
using std::uint8_t;
struct S {
  uint8_t b;
  size_t size;
};
} // namespace n
int main() {
  const unsigned long n = 3;
  size_t m = n;
  string s(m, 'a');
  vector<size_t> v(m, n);
  map<string, n::pair<int, size_t>> t;
  t["x"] = {1, m};
  n::S q{250, 7};
  q.b += 10;
  ptrdiff_t d = &v[2] - &v[0];
  std::printf("%lu %zu %s %zu %zu %d %zu %td\n", n, m, s.c_str(), v.size(),
              t["x"].second, q.b, q.size, d);
}
