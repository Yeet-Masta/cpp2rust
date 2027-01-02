// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Algorithms whose calls are limited.
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <iterator>
#include <queue>
#include <sstream>
#include <string>
#include <vector>
struct P {
  int k, v;
};
bool less(const P &a, const P &b) { return a.k < b.k; }
int main() {
  std::vector<P> v;
  for (int i = 0; i < 20; ++i)
    v.push_back({i * 7 % 5, i});
  std::make_heap(v.begin(), v.end(), less);
  for (auto &p : v)
    printf("%d:%d ", p.k, p.v);
  puts("");
  std::pop_heap(v.begin(), v.end(), less);
  v.back() = {2, 99};
  std::push_heap(v.begin(), v.end(), less);
  for (auto &p : v)
    printf("%d:%d ", p.k, p.v);
  puts("");
  std::sort_heap(v.begin(), v.end(), less);
  for (auto &p : v)
    printf("%d:%d ", p.k, p.v);
  puts("");
  for (int i = 0; i < 20; ++i)
    v[i] = {i * 7 % 5, i};
  std::partial_sort(v.begin(), v.begin() + 7, v.end(), less);
  for (auto &p : v)
    printf("%d:%d ", p.k, p.v);
  puts("");
  std::vector<P> w(6);
  std::partial_sort_copy(v.begin(), v.end(), w.begin(), w.end(), less);
  for (auto &p : w)
    printf("%d:%d ", p.k, p.v);
  puts("");
  auto mm = std::minmax_element(v.begin(), v.end(), less);
  printf("%d %d\n", int(mm.first - v.begin()), int(mm.second - v.begin()));
  int calls = 0;
  std::is_partitioned(v.begin(), v.end(), [&](const P &p) {
    ++calls;
    return p.k < 2;
  });
  printf("%d\n", calls);
  std::vector<bool> b{true, false, true, false, false, true};
  std::make_heap(b.begin(), b.end());
  std::sort_heap(b.begin(), b.end());
  for (bool x : b)
    printf("%d", x);
  puts("");
  char c[3] = "xy";
  std::fill_n(c, true, 'z');
  puts(c);
  std::priority_queue<std::string> q;
  for (auto s : {"b", "d", "a", "c", "e"})
    q.push(s);
  while (!q.empty()) {
    printf("%s", q.top().c_str());
    q.pop();
  }
  puts("");
  printf("%.10g %.10g\n", std::hypot(2.0, 3.0, 6.0),
         (double)std::hypot(1, 2.0f, 2));
  std::stringstream ss("12345 6");
  std::string o(5, '0');
  typedef std::istreambuf_iterator<char> It;
  std::copy_n(It(ss), 2, o.begin());
  puts(o.c_str());
  std::copy_n(It(ss), 3, o.begin() + 2);
  puts(o.c_str());
}
