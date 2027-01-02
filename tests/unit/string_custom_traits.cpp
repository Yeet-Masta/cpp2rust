// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Strings with traits and allocators of the program.
#include <iostream>
#include <sstream>
#include <string>
struct Tr : std::char_traits<char> {
  static char up(char c) { return c >= 'a' && c <= 'z' ? c - 32 : c; }
  static bool eq(char a, char b) { return up(a) == up(b); }
  static bool lt(char a, char b) { return up(a) < up(b); }
  static int compare(const char *a, const char *b, size_t n) {
    for (; n; --n, ++a, ++b) {
      if (lt(*a, *b))
        return -1;
      if (lt(*b, *a))
        return 1;
    }
    return 0;
  }
  static const char *find(const char *s, size_t n, const char &c) {
    for (; n; --n, ++s)
      if (eq(*s, c))
        return s;
    return nullptr;
  }
};
typedef std::basic_string<char, Tr> S;
template <class T> struct Al {
  typedef T value_type;
  Al() = default;
  template <class U> Al(const Al<U> &) {}
  T *allocate(size_t n) {
    ++count;
    return std::allocator<T>().allocate(n);
  }
  void deallocate(T *p, size_t n) {
    --count;
    std::allocator<T>().deallocate(p, n);
  }
  static int count;
  bool operator==(const Al &) const { return true; }
  bool operator!=(const Al &) const { return false; }
};
template <class T> int Al<T>::count = 0;
typedef std::basic_string<char, std::char_traits<char>, Al<char>> SA;
int main() {
  S a("Hello"), b = "hELLO";
  std::cout << (a == b) << (a < "help") << a.find("LL") << a.find('O') << '\n';
  a.insert(0, "zz");
  a.insert(a.begin(), 'c');
  a.insert(0, 1, 'd');
  a.erase(0, 1);
  a.erase(a.begin());
  a.replace(0, 1, "b");
  a.replace(a.begin(), a.begin() + 1, 2, 'c');
  S c = 'c' + a + b + "d";
  std::cout << c.c_str() << ' ' << c.size() << '\n';
  {
    SA x("some long string, longer than any buffer"), y = x + "!";
    std::cout << x << y << '\n';
    std::istringstream in("first second,third");
    in >> x;
    getline(in, y, ',');
    std::cout << x << '|' << y << '\n';
  }
  std::cout << Al<char>::count << '\n';
  std::basic_string<short> sh;
  sh.push_back(3);
  sh.append(3, 4);
  sh += sh;
  for (short v : sh)
    std::cout << v << ' ';
  std::cout << sh.size() << '\n';
  std::wstring w(L"abc");
  w.insert(w.begin(), L'c');
  w.insert(0, 2, L'd');
  std::wstring w2 = w.substr(1);
  std::cout << w2.size() << (w2 == L"dcabc") << std::hash<std::wstring>()(w) % 7
            << '\n';
}
