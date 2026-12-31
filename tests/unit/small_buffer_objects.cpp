// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <iostream>
#include <memory>
#include <new>
#include <string>
#include <utility>
#include <vector>
struct Shape {
  virtual ~Shape() { std::cout << "~S "; }
  virtual double area() const = 0;
  virtual Shape *move_to(void *) = 0;
  int id = 1;
};
struct Sq : Shape {
  double s;
  Sq(double s) : s(s) {}
  double area() const override { return s * s; }
  Shape *move_to(void *p) override { return new (p) Sq(std::move(*this)); }
};
struct Named : Shape {
  std::string n;
  Named(std::string n) : n(std::move(n)) { id = 2; }
  ~Named() override { std::cout << "~N" << n << ' '; }
  double area() const override { return n.size(); }
  Shape *move_to(void *p) override { return new (p) Named(std::move(*this)); }
};
class Holder {
  alignas(std::max_align_t) unsigned char b_[64];
  Shape *p_;

public:
  template <class T, class... A>
  explicit Holder(std::in_place_type_t<T>, A &&...a)
      : p_(new (b_) T(std::forward<A>(a)...)) {}
  Holder(Holder &&o) : p_(o.p_->move_to(b_)) {}
  ~Holder() { p_->~Shape(); }
  Shape *operator->() { return p_; }
  bool here() const {
    return static_cast<const void *>(p_) == static_cast<const void *>(b_);
  }
};
template <class Sig> class Fn;
template <class R, class... A> class Fn<R(A...)> {
  struct Ops {
    R (*call)(void *, A...);
    void (*destroy)(void *);
    void (*copy)(const void *, void *);
  };
  template <class F> static const Ops *ops() {
    static const Ops o{
        [](void *p, A... a) -> R { return (*static_cast<F *>(p))(a...); },
        [](void *p) { static_cast<F *>(p)->~F(); },
        [](const void *s, void *d) { new (d) F(*static_cast<const F *>(s)); }};
    return &o;
  }
  mutable std::aligned_storage_t<48> b_;
  const Ops *o_;

public:
  template <class F> Fn(F f) : o_(ops<F>()) {
    static_assert(sizeof(F) <= 48);
    new (&b_) F(std::move(f));
  }
  Fn(const Fn &x) : o_(x.o_) { o_->copy(&x.b_, &b_); }
  ~Fn() { o_->destroy(&b_); }
  R operator()(A... a) const { return o_->call(&b_, a...); }
};
int main() {
  {
    Holder a(std::in_place_type<Sq>, 3.0), b(std::in_place_type<Named>, "abc");
    std::cout << a->area() << b->area() << a.here() << b.here() << b->id
              << '\n';
    Holder c(std::move(b));
    c->id = 9;
    std::cout << c->area() << b->area() << c->id << b->id << '\n';
  }
  std::cout << '\n';
  std::string s = "cap";
  int n = 0;
  Fn<std::string(int)> f([s, n](int k) mutable {
    n += k;
    return s + std::to_string(n);
  });
  Fn<std::string(int)> g = f;
  std::cout << f(1) << f(2) << g(5) << '\n';
  std::vector<Fn<int(int)>> v;
  std::vector<int> base{1, 2};
  v.push_back([base](int i) { return base[i]; });
  v.push_back([](int i) { return -i; });
  for (auto &h : v)
    std::cout << h(1) << ' ';
  std::cout << '\n';
}
