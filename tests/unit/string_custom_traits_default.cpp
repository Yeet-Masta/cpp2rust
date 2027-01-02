// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Strings whose traits ignore the case.
#include <deque>
#include <iostream>
#include <list>
#include <map>
#include <queue>
#include <set>
#include <sstream>
#include <stack>
#include <string>
#include <unordered_map>
#include <unordered_set>
struct Tr : std::char_traits<char> {
  static bool eq(char a, char b) { return (a | 32) == (b | 32); }
};
typedef std::basic_string<char, Tr> S;
template <class T> struct Al {
  typedef T value_type;
  Al() = default;
  template <class U> Al(const Al<U> &) {}
  T *allocate(size_t n) { return std::allocator<T>().allocate(n); }
  void deallocate(T *p, size_t n) { std::allocator<T>().deallocate(p, n); }
  bool operator==(const Al &) const { return true; }
  bool operator!=(const Al &) const { return false; }
};
typedef std::basic_string<char, std::char_traits<char>, Al<char>> SA;
int main() {
  S a("abc"), b = "x";
  a += b;
  a.insert(0, "zz");
  a.insert(a.begin(), 'c');
  a.insert(0, 1, 'c');
  a.erase(0, 1);
  a.erase(a.begin());
  a.replace(0, 1, "b");
  a.replace(a.begin(), a.end(), "q");
  a.replace(a.begin(), a.begin() + 1, 2, 'c');
  a.insert(a.begin(), 2, 'd');
  a.insert(a.begin(), b.begin(), b.end());
  a.insert(a.begin(), {'1', '2'});
  S c = a + b + 'c' + "d";
  c = 'c' + c;
  if (a == b || a < "x")
    std::cout.put('c');
  std::basic_ostringstream<char, Tr> os;
  os << a;
  std::basic_istringstream<char, Tr> is(a);
  is >> b;
  getline(is, b);
  SA x("abc"), y;
  std::cout << x << y;
  std::cin >> x;
  getline(std::cin, y, ',');
  x = y + "z";
  std::basic_string<short> sh;
  sh.push_back(3);
  sh.append(3, 4);
  sh += sh;
  std::basic_string<unsigned char> uc;
  uc.push_back(3);
  std::wstring w(L"abc");
  w.insert(w.begin(), L'c');
  w.insert(0, 2, L'c');
  std::u16string u(u"abc");
  std::wcout << w;
  std::map<int, int> m;
  m.insert({1, 2});
  m.insert(m.begin(), {1, 2});
  m.try_emplace(1, 2);
  m.try_emplace(m.begin(), 1, 2);
  m.insert_or_assign(m.begin(), 1, 2);
  auto n = m.extract(1);
  m.insert(m.begin(), std::move(n));
  m.swap(m);
  std::unordered_multimap<int, int> um;
  um.insert({1, 2});
  um.insert(um.begin(), {1, 2});
  um.emplace_hint(um.begin(), 1, 2);
  auto un = um.extract(1);
  um.insert(um.begin(), std::move(un));
  std::unordered_map<int, int> uu;
  uu.insert(uu.begin(), {1, 2});
  uu.insert(uu.begin(), std::make_pair(1L, 2L));
  uu.try_emplace(uu.begin(), 1, 2);
  uu.insert_or_assign(uu.begin(), 1, 2);
  std::list<int> l;
  l.sort();
  std::stack<int> s1, s2;
  bool q = s1 < s2 || s1 >= s2;
  std::queue<int> q1, q2;
  q = q1 != q2 || q1 <= q2;
#if __cplusplus >= 202002L
  q = (q1 <=> q2) == 0;
  std::erase_if(m, [](auto &) { return true; });
  std::deque<int> d;
  q = (d.crbegin() <=> d.rbegin()) == 0;
#endif
}
