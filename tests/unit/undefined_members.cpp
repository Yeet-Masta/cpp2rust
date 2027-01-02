// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members that are only used in unevaluated operands.
#define _GLIBCXX_DEBUG
#include <cstdio>
#include <type_traits>
#include <utility>
#include <vector>
// Never defined, and only used in unevaluated operands.
struct Iter {
  Iter();
  Iter(const Iter &) noexcept(false);
  Iter &operator++();
  Iter operator++(int);
  const int &operator*() const;
  const int *operator->() const;
  operator bool() const;
};
struct Move {
  Move();
  Move(Move &&);
  Move &operator=(Move &&);
  void f(int);
  static long g();
};
template <class T> struct Holder {
  T t;
  void swap(Holder &o) noexcept(noexcept(T(std::declval<T &>()))) {
    T copy(t);
    (void)o;
  }
};
int main() {
  struct Local {
    Local();
    Local(Local &&);
    int get() const;
  };
  static_assert(std::is_default_constructible_v<Local>);
  static_assert(std::is_move_constructible_v<Local>);
  static_assert(!std::is_copy_constructible_v<Local>);
  printf("%d\n", noexcept(std::declval<Holder<Iter> &>().swap(
                     std::declval<Holder<Iter> &>())));
  printf("%zu\n", sizeof(decltype(std::declval<Local>().get())));
  printf("%zu\n", sizeof(decltype(Move::g())));
  std::vector<int> v{1, 2, 3};
  for (int i : v)
    printf("%d\n", i);
}
