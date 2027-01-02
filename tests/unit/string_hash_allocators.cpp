// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Hashes of strings with other allocators.
#include <iostream>
#include <memory>
#include <memory_resource>
#include <string>
#include <unordered_map>
#include <unordered_set>
template <class T, int N = 1, class U = void> struct Al {
  using value_type = T;
  template <class V> struct rebind {
    using other = Al<V, N, U>;
  };
  Al() {}
  template <class V> Al(const Al<V, N, U> &) {}
  T *allocate(size_t n) { return std::allocator<T>().allocate(n); }
  void deallocate(T *p, size_t n) { std::allocator<T>().deallocate(p, n); }
  template <class V> bool operator==(const Al<V, N, U> &) const { return true; }
  template <class V> bool operator!=(const Al<V, N, U> &) const {
    return false;
  }
};
template <class T> struct Simple {
  using value_type = T;
  Simple() {}
  template <class V> Simple(const Simple<V> &) {}
  T *allocate(size_t n) { return std::allocator<T>().allocate(n); }
  void deallocate(T *p, size_t n) { std::allocator<T>().deallocate(p, n); }
  template <class V> bool operator==(const Simple<V> &) const { return true; }
  template <class V> bool operator!=(const Simple<V> &) const { return false; }
};
template <class S> void test(S a, S b) {
  std::unordered_set<S> s{a, b, a};
  std::cout << s.size() << s.count(a)
            << (std::hash<S>()(a) == std::hash<S>()(S(a))) << '\n';
}
int main() {
  test<std::string>("a", "b");
  test<std::wstring>(L"a", L"b");
  test<std::u16string>(u"a", u"b");
  test<std::pmr::string>("a", "b");
  test<std::pmr::wstring>(L"a", L"b");
  test<std::basic_string<char, std::char_traits<char>, Simple<char>>>("a", "b");
  test<std::basic_string<wchar_t, std::char_traits<wchar_t>, Simple<wchar_t>>>(
      L"a", L"b");
}
