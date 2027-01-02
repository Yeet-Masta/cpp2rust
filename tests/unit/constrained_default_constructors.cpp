// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Defaulted constructors whose requirements are not met.

#include <concepts>
#include <cstdio>
#include <optional>
#include <string>

template <class T> struct Box : std::optional<T> {
  using std::optional<T>::optional;
  Box()
    requires std::default_initializable<T>
      : std::optional<T>{std::in_place} {}
  Box(const Box &) = default;
  using std::optional<T>::operator=;
  Box &operator=(const Box &o) {
    if (this != &o) {
      if ((bool)o)
        this->emplace(*o);
      else
        this->reset();
    }
    return *this;
  }
};
template <class V, class F> struct View {
  V b = V();
  Box<F> f;
  View()
    requires std::default_initializable<V> && std::default_initializable<F>
  = default;
  View(V b, F f) : b(b), f(std::move(f)) {}
  auto at(int i) const { return (*f)(b + i); }
};
int main() {
  auto f = [s = std::string("q")](int i) { return s.size() + i; };
  View<int, decltype(f)> v(3, f);
  auto w = v;
  w = v;
  printf("%zu %zu\n", v.at(4), w.at(5));
  View<View<int, decltype(f)>, int> *p = nullptr;
  (void)p;
}
