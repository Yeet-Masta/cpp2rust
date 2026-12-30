// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <cstdio>
#include <map>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <vector>
template <class S> void show(const S &s) {
  printf("%zu:", s.size());
  for (auto c : s)
    printf(" %x", (unsigned)c);
  printf(" [%u]\n", (unsigned)s.c_str()[s.size()]);
}
template <class C, class S = std::basic_string<C>>
void test(const C *abc, const C *cd) {
  S a = abc, e;
  show(a);
  show(e);
  a += cd;
  a += a;
  show(a);
  a.append(3, abc[0]);
  a.push_back(cd[1]);
  show(a);
  printf("%zu %zu %zu %d\n", a.find(cd), a.rfind(cd), a.find(abc[2]),
         a.find(cd, 9) == S::npos);
  printf("%zu %zu %zu %zu\n", a.find_first_of(cd), a.find_last_of(abc),
         a.find_first_not_of(abc), a.find_last_not_of(cd));
  S b = a.substr(2, 4);
  show(b);
  b.insert(1, a, 0, 2);
  show(b);
  b.erase(0, 1);
  show(b);
  b.replace(1, 2, abc);
  show(b);
  b.insert(b.begin(), 2, cd[0]);
  show(b);
  printf("%d %d %d %d\n", a == b, a < b, b < a, a != abc);
  show(a + b);
  show(abc + b);
  show(b + cd[0]);
  show(std::move(b) + cd);
  S m = std::move(a);
  show(m);
  show(a);
  a = m;
  m = abc;
  std::swap(a, m);
  show(a);
  show(m);
  m.resize(3);
  show(m);
  m.resize(5, cd[1]);
  show(m);
  m.clear();
  show(m);
  printf("%d\n", m.empty());
  std::sort(a.begin(), a.end());
  std::reverse(a.begin(), a.end());
  show(a);
  show(S(a.rbegin(), a.rend()));
  a.erase(std::remove(a.begin(), a.end(), abc[0]), a.end());
  show(a);
  std::map<S, int> k;
  k[abc] = 1;
  k[cd] = 2;
  k[abc]++;
  for (auto &p : k) {
    printf("%d ", p.second);
    show(p.first);
  }
  printf("%d\n", a.compare(1, 1, cd));
  try {
    a.at(99);
  } catch (std::exception &x) {
    puts("range");
  }
  try {
    a.substr(99);
  } catch (std::out_of_range &x) {
    puts("range");
  }
}
int main() {
  test<wchar_t>(L"abc", L"cd");
  test<char16_t>(u"abc", u"cd");
  test<char32_t>(U"abc", U"cd");
  std::vector<std::wstring> v{L"z", L"y", L"xx"};
  std::sort(v.begin(), v.end());
  for (auto &s : v)
    show(s);
  std::unordered_map<std::wstring, int> um;
  um[L"k"] = 4;
  printf("%d %zu\n", um[L"k"], um.count(L"j"));
  std::wstring w = {L'a', L'b'};
  w = L'c';
  w = {L'd', L'e'};
  show(w);
  show(std::string(w.begin(), w.end()));
}
