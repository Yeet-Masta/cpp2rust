// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <deque>
#include <forward_list>
#include <iostream>
#include <list>
#include <map>
#include <set>
#include <string>
#include <unordered_map>
#include <vector>
static int live, total;
template <class T> struct A {
  using value_type = T;
  int id = 0;
  A(int i = 0) : id(i) {}
  template <class U> A(const A<U> &o) : id(o.id) {}
  T *allocate(std::size_t n) {
    live++;
    total++;
    return static_cast<T *>(::operator new(n * sizeof(T)));
  }
  void deallocate(T *p, std::size_t) {
    live--;
    ::operator delete(p);
  }
  friend bool operator==(const A &a, const A &b) { return a.id == b.id; }
  friend bool operator!=(const A &a, const A &b) { return a.id != b.id; }
};
int main() {
  {
    std::vector<int, A<int>> v(A<int>(3));
    v.push_back(1);
    v.push_back(2);
    std::cout << v.size() << live << v.get_allocator().id << '\n';
  }
#if 1
  {
    std::list<int, A<int>> v(A<int>(3));
    v.push_back(1);
    std::cout << v.size() << (live > 0) << v.get_allocator().id << '\n';
  }
  {
    std::map<int, int, std::less<int>, A<std::pair<const int, int>>> v;
    v[1] = 2;
    std::cout << v.size() << (live > 0) << '\n';
  }
  {
    std::basic_string<char, std::char_traits<char>, A<char>> s =
        "a long string that is not in the buffer";
    std::cout << s << (live > 0) << '\n';
  }
#endif
  std::cout << live << (total > 0) << '\n';
}
