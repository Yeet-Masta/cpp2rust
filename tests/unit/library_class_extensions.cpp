// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Library classes with classes of the program as arguments or specializations.
#include <cstdio>
#include <functional>
#include <memory>
#include <optional>
#include <variant>
struct Fancy {
  explicit Fancy(int *p) : p_(p) {}
  int *get() const noexcept { return p_; }

private:
  int *p_;
};
template <> struct std::pointer_traits<Fancy> {
  using pointer = Fancy;
  using element_type = int;
  using difference_type = std::ptrdiff_t;
  static int *to_address(const Fancy &p) noexcept { return p.get(); }
};
struct Arrow {
  using element_type = int;
  explicit Arrow(int *p) : p_(p) {}
  int *operator->() const noexcept { return p_; }

private:
  int *p_;
};
struct NoCopy {
  NoCopy() = default;
  NoCopy(const NoCopy &) = delete;
  NoCopy &operator=(const NoCopy &) = default;
  NoCopy(NoCopy &&) = default;
  NoCopy &operator=(NoCopy &&) = default;
  int v = 1;
};
struct NonTrivial {
  constexpr NonTrivial() : x(0) {}
  constexpr NonTrivial(int p) : x(p) {}
  ~NonTrivial() { puts("gone"); }
  int x;
};
template <typename T> struct Compose : T {
  std::variant<T, int> v;
};
template <typename T, typename V> bool bad(V &v) {
  struct Throws {
    operator T() const { throw 1; }
  };
  try {
    v.template emplace<T>(Throws{});
  } catch (int) {
    return v.valueless_by_exception();
  }
  return false;
}
template <typename V> int copies(V &v) {
  struct ThrowOnCopy {
    ThrowOnCopy() = default;
    ThrowOnCopy(const ThrowOnCopy &) { throw 2; }
    int operator()() { return 1; }
  };
  ThrowOnCopy t;
  try {
    v.template emplace<1>(t);
  } catch (int i) {
    return i;
  }
  return 0;
}
struct Counted {
  static int live;
  Counted() { ++live; }
  Counted(const Counted &) { ++live; }
  ~Counted() { --live; }
  int i = 0;
};
int Counted::live = 0;
template <class T> bool same(std::function<int()> &f, T &obj) {
  auto *p = f.target<std::reference_wrapper<T>>();
  return p && std::addressof(p->get()) == std::addressof(obj);
}
struct Fn {
  int operator()() const { return 42; }
  int operator()() { return 17; }
};
int main() {
  int i = 5;
  Fancy f(&i);
  Arrow a(&i);
  printf("%d %d\n", *std::to_address(f), *std::to_address(a));
  std::optional<NoCopy> o, q;
  o.emplace();
  q.emplace();
  o->v = 4;
  q = std::move(o);
  printf("%d\n", q->v);
  {
    Compose<NonTrivial> c;
    c.v = 3;
    c.v = NonTrivial(8);
    printf("%d %d\n", std::get<0>(c.v).x, c.x);
  }
  std::variant<int, Counted, std::shared_ptr<int>> v(3);
  printf("%d\n", bad<std::shared_ptr<int>>(v));
  std::variant<int, std::function<int()>> w(4);
  printf("%d %zu\n", copies(w), w.index() + 1);
  Fn x;
  const Fn &y = x;
  std::function<int()> g(std::ref(x)), h(std::cref(x));
  printf("%d %d %d %d %d\n", g(), h(), same(g, x), same(h, y), same(h, x));
}
