// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Function objects whose overloads are chosen by expressions.

#include <cstdio>
#include <type_traits>
#include <utility>
#define RET(E)                                                                 \
  ->decltype((E)) { return (E); }
template <unsigned P> struct prio : prio<P - 1> {};
template <> struct prio<0> {};
#define static_const static constexpr
template <class T> T &&dv();
struct {
  template <class T>
  constexpr auto operator()(T &&v) const
      RET(std::forward<T>(v)) template <class T>
      constexpr auto operator()(T *v) const RET(*v)
} static_const deref;
struct {
private:
template <class A, class T, class... Ts>
auto impl(A &&a, prio<2>, T &&v, Ts &&...ds) const
    RET((deref(std::forward<T>(v)).*std::forward<A>(a))(
        std::forward<Ts>(ds)...)) template <class A, class T>
    auto impl(A &&a, prio<1>, T &&v) const
    RET((deref(std::forward<T>(v))).*
        std::forward<A>(a)) template <class A, class... Ts>
    auto impl(A &&a, prio<0>, Ts &&...ds) const
    RET(deref(std::forward<A>(a))(std::forward<Ts>(ds)...)) public
    : template <class A, class... Ts>
      auto operator()(A &&a, Ts &&...ds) const
      RET(impl(std::forward<A>(a), prio<16>(), std::forward<Ts>(ds)...))
} static_const invoke;
struct {
  template <class T>
  auto impl(const T &v, prio<1>) const RET(v.len()) template <class T>
  int impl(const T &, prio<0>) const {
    return -1;
  }

public:
  template <class T> auto operator()(const T &v) const RET(impl(v, prio<16>()))
} static_const len;
template <class K, class V> struct pr {
  K first;
  V second;
  int total() const { return first + second; }
};
template <class T> struct arr {
  T *p;
  int n;
  T *begin() const { return p; }
  T *end() const { return p + n; }
  int len() const { return n; }
};
template <class It, class F> struct mapit {
  mapit(const It &it, F f) : it(it), f(f) {}
  auto operator*() const -> decltype(invoke(dv<F>(), *dv<It>())) {
    return invoke(f, *it);
  }
  mapit &operator++() {
    ++it;
    return *this;
  }
  bool operator!=(const mapit &o) const { return it != o.it; }
  mapit begin() const { return *this; }
  It it;
  F f;
};
template <class K, class V> struct hm {
  struct item {
    K key;
    V value;
    pr<K, V> get() const { return pr<K, V>{key, value}; }
    const K &k() const { return key; }
    pr<const K &, V &> ref() { return pr<const K &, V &>{key, value}; }
  };
  item items[4];
  int n = 0;
  void add(K k, V v) { items[n++] = item{k, v}; }
  auto iter() const RET((mapit<const item *, decltype(&item::get)>(
      items, &item::get))) auto keys() const
      RET((mapit<const item *, decltype(&item::k)>(items, &item::k)))
          hm() = default;
  template <class H> explicit hm(const H &o, int c) {
    auto it = o.iter();
    for (int i = 0; i < c; i++, ++it) {
      auto p = *it;
      add(p.first, p.second);
    }
  }
  int len() const { return n; }
};
struct Sub : hm<int, int> {
  Sub() = default;
  Sub(const Sub &o) : hm<int, int>(static_cast<const hm<int, int> &>(o), o.n) {}
};
int plain(int a, int b) { return a * 10 + b; }
int main() {
  hm<int, int> m;
  m.add(1, 2);
  m.add(3, 4);
  hm<int, int> c(m, 2);
  std::printf("%d %d %d\n", c.n, c.items[1].key, c.items[1].value);
  auto k = c.keys();
  ++k;
  std::printf("%d\n", *k);
  std::printf("%d %d\n", len(c), len(5));
  std::printf("%d %d\n", invoke(&pr<int, int>::total, pr<int, int>{5, 6}),
              invoke(&pr<int, int>::second, pr<int, int>{5, 6}));
  pr<int, int> q{7, 8};
  std::printf("%d %d %d\n", invoke(&pr<int, int>::total, q),
              invoke(&pr<int, int>::total, &q), invoke(plain, 4, 2));
  Sub s;
  s.add(8, 9);
  Sub t(s);
  std::printf("%d %d\n", t.n, t.items[0].value);
  std::printf("%d\n", (*t.iter()).total());
}
