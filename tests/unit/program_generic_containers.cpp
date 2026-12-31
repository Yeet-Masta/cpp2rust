// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <array>
#include <cstdint>
#include <cstring>
#include <iostream>
#include <iterator>
#include <memory>
#include <new>
#include <stdexcept>
#include <string>
#include <tuple>
#include <type_traits>
#include <utility>
#include <vector>
template <class T, size_t N> class SmallVec {
  alignas(T) unsigned char buf_[N * sizeof(T)];
  T *d_ = reinterpret_cast<T *>(buf_);
  size_t n_ = 0, c_ = N;
  bool heap() const { return d_ != reinterpret_cast<const T *>(buf_); }
  void grow() {
    size_t c = c_ * 2;
    T *p = static_cast<T *>(::operator new(c * sizeof(T)));
    for (size_t i = 0; i < n_; ++i) {
      new (p + i) T(std::move(d_[i]));
      d_[i].~T();
    }
    if (heap())
      ::operator delete(d_);
    d_ = p;
    c_ = c;
  }

public:
  SmallVec() = default;
  SmallVec(const SmallVec &) = delete;
  ~SmallVec() {
    for (size_t i = 0; i < n_; ++i)
      d_[i].~T();
    if (heap())
      ::operator delete(d_);
  }
  template <class... A> T &emplace_back(A &&...a) {
    if (n_ == c_)
      grow();
    return *new (d_ + n_++) T(std::forward<A>(a)...);
  }
  T *begin() { return d_; }
  T *end() { return d_ + n_; }
  size_t size() const { return n_; }
  bool inlined() const { return !heap(); }
};
template <class T> class ListNodeIter;
template <class T> class SList {
  struct Node {
    T v;
    std::unique_ptr<Node> next;
  };
  std::unique_ptr<Node> h_;
  size_t n_ = 0;

public:
  class iterator {
    Node *p_;

  public:
    using iterator_category = std::forward_iterator_tag;
    using value_type = T;
    using difference_type = std::ptrdiff_t;
    using pointer = T *;
    using reference = T &;
    explicit iterator(Node *p = nullptr) : p_(p) {}
    reference operator*() const { return p_->v; }
    pointer operator->() const { return &p_->v; }
    iterator &operator++() {
      p_ = p_->next.get();
      return *this;
    }
    iterator operator++(int) {
      auto t = *this;
      ++*this;
      return t;
    }
    bool operator==(const iterator &o) const { return p_ == o.p_; }
    bool operator!=(const iterator &o) const { return !(*this == o); }
  };
  void push(T v) {
    h_ = std::make_unique<Node>(Node{std::move(v), std::move(h_)});
    ++n_;
  }
  void reverse() {
    std::unique_ptr<Node> r;
    while (h_) {
      auto n = std::move(h_->next);
      h_->next = std::move(r);
      r = std::move(h_);
      h_ = std::move(n);
    }
    h_ = std::move(r);
  }
  iterator begin() { return iterator(h_.get()); }
  iterator end() { return iterator(); }
  size_t size() const { return n_; }
};
template <class... Ts> struct TypeList {
  static constexpr size_t size = sizeof...(Ts);
};
template <class L, template <class> class F> struct Map;
template <class... Ts, template <class> class F>
struct Map<TypeList<Ts...>, F> {
  using type = TypeList<typename F<Ts>::type...>;
};
template <class Tup, class F, size_t... I>
void eachImpl(Tup &&t, F &&f, std::index_sequence<I...>) {
  (f(I, std::get<I>(t)), ...);
}
template <class Tup, class F> void each(Tup &&t, F &&f) {
  eachImpl(std::forward<Tup>(t), std::forward<F>(f),
           std::make_index_sequence<std::tuple_size_v<std::decay_t<Tup>>>{});
}
struct Tracker {
  static int live;
  int v;
  Tracker(int v = 0) : v(v) { ++live; }
  Tracker(const Tracker &o) : v(o.v) { ++live; }
  Tracker(Tracker &&o) noexcept : v(std::exchange(o.v, -1)) { ++live; }
  Tracker &operator=(Tracker o) noexcept {
    std::swap(v, o.v);
    return *this;
  }
  ~Tracker() { --live; }
};
int Tracker::live = 0;
class BigInt {
  std::vector<uint32_t> d_;
  void trim() {
    while (d_.size() > 1 && !d_.back())
      d_.pop_back();
  }

public:
  BigInt(uint64_t v = 0) {
    do {
      d_.push_back(uint32_t(v % 1000000000));
      v /= 1000000000;
    } while (v);
  }
  BigInt &operator*=(uint32_t m) {
    uint64_t c = 0;
    for (auto &x : d_) {
      c += uint64_t(x) * m;
      x = uint32_t(c % 1000000000);
      c /= 1000000000;
    }
    if (c)
      d_.push_back(uint32_t(c));
    trim();
    return *this;
  }
  friend BigInt operator+(const BigInt &a, const BigInt &b) {
    BigInt r;
    r.d_.clear();
    uint64_t c = 0;
    for (size_t i = 0; i < std::max(a.d_.size(), b.d_.size()) || c; ++i) {
      if (i < a.d_.size())
        c += a.d_[i];
      if (i < b.d_.size())
        c += b.d_[i];
      r.d_.push_back(uint32_t(c % 1000000000));
      c /= 1000000000;
    }
    return r;
  }
  std::string str() const {
    std::string s = std::to_string(d_.back());
    for (auto it = std::next(d_.rbegin()); it != d_.rend(); ++it) {
      auto p = std::to_string(*it);
      s += std::string(9 - p.size(), '0') + p;
    }
    return s;
  }
};
struct Guard {
  const char *n;
  Guard(const char *n) : n(n) {}
  ~Guard() { std::cout << '~' << n << ' '; }
};
int risky(int d) {
  Guard g("risky");
  if (d == 0)
    throw std::out_of_range("deep");
  try {
    Guard h("inner");
    return risky(d - 1) + 1;
  } catch (const std::logic_error &e) {
    std::cout << 'c' << d << ' ';
    if (d < 2)
      throw;
    return d * 10;
  }
}
int main() {
  {
    SmallVec<Tracker, 2> v;
    for (int i = 0; i < 5; ++i)
      v.emplace_back(i);
    int s = 0;
    for (auto &t : v)
      s += t.v;
    std::cout << s << v.size() << v.inlined() << Tracker::live << '\n';
  }
  std::cout << Tracker::live << '\n';
  SList<std::string> l;
  for (auto s : {"c", "b", "a"})
    l.push(s);
  l.reverse();
  for (auto &s : l)
    std::cout << s;
  std::cout << std::distance(l.begin(), l.end())
            << (std::find(l.begin(), l.end(), "b") != l.end())
            << std::next(l.begin())->size() << '\n';
  static_assert(
      std::is_same_v<Map<TypeList<int &, char &>, std::remove_reference>::type,
                     TypeList<int, char>>);
  each(std::make_tuple(1, "two", 3.5, 'c'),
       [](size_t i, const auto &x) { std::cout << i << '=' << x << ' '; });
  std::cout << '\n';
  BigInt f(1), a(0), b(1);
  for (int i = 2; i <= 30; ++i)
    f *= i;
  for (int i = 0; i < 100; ++i) {
    auto c = a + b;
    a = std::move(b);
    b = std::move(c);
  }
  std::cout << f.str() << ' ' << a.str() << '\n';
  std::cout << risky(3) << '\n';
  std::vector<Tracker> tv(3, Tracker(4));
  tv.insert(tv.begin() + 1, Tracker(8));
  tv.erase(tv.begin());
  std::sort(tv.begin(), tv.end(), [](auto &x, auto &y) { return x.v > y.v; });
  for (auto &t : tv)
    std::cout << t.v;
  std::cout << Tracker::live << '\n';
}
