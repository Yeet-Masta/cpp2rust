// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The capacities of strings, and copies of views.
#include <cstdio>
#include <stdexcept>
#include <string>
#include <string_view>
struct Name : std::string {
  template <class... A> Name(A &&...a) : std::string(std::forward<A>(a)...) {}
};
template <class... A> void show(A &&...a) {
  std::string s(std::forward<A>(a)...);
  Name n(std::forward<A>(a)...);
  printf("%s|%s\n", s.c_str(), n.c_str());
}
int main() {
  std::allocator<char> alloc;
  const std::string l = "lvalue";
  show();
  show(alloc);
  show(l);
  show(l, 2);
  show(l, 2, alloc);
  show(l, 2, 3);
  show(l, 2, 3, alloc);
  show("C string", 4);
  show("C string", 4, alloc);
  show("C string", alloc);
  show(5, 'x');
  show(5, 'x', alloc);
  show(l.begin(), l.end());
  show(l.begin(), l.end(), alloc);
  show(std::initializer_list<char>{'a', 'b'});
  show(std::initializer_list<char>{'a', 'b'}, alloc);
  show(l, alloc);
  show(std::string_view("view"));
  show(std::string_view("view"), alloc);
  show("substring", 3, 6);
  show(std::string_view("substring"), 3, 6, alloc);
  try {
    std::string s("abc", 5, 1);
  } catch (const std::out_of_range &) {
    puts("range");
  }
  std::string r;
  r.reserve(100);
  printf("%d\n", r.capacity() >= 100);
  r = "abc";
  r.shrink_to_fit();
  printf("%d\n", r.capacity() < 100);
}
