// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdlib>
#include <iostream>
#include <new>
#include <string>
#include <utility>
template <class T> class Vec {
  T *d_ = nullptr;
  size_t n_ = 0, c_ = 0;
  void grow() {
    size_t c = c_ ? c_ * 2 : 2;
    T *d = static_cast<T *>(::operator new(c * sizeof(T)));
    for (size_t i = 0; i < n_; ++i) {
      new (d + i) T(std::move(d_[i]));
      d_[i].~T();
    }
    ::operator delete(d_);
    d_ = d;
    c_ = c;
  }

public:
  Vec() = default;
  ~Vec() {
    for (size_t i = n_; i-- > 0;)
      d_[i].~T();
    ::operator delete(d_);
  }
  template <class... A> T &emplace(A &&...a) {
    if (n_ == c_)
      grow();
    T *p = new (d_ + n_) T(std::forward<A>(a)...);
    ++n_;
    return *p;
  }
  void pop() { d_[--n_].~T(); }
  T &operator[](size_t i) { return d_[i]; }
  size_t size() const { return n_; }
  T *begin() { return d_; }
  T *end() { return d_ + n_; }
};
struct Rec {
  int id;
  std::string name;
  Vec<std::string> tags;
  Rec(int i, std::string n) : id(i), name(std::move(n)) {}
  Rec(Rec &&o) noexcept : id(o.id), name(std::move(o.name)) {
    for (auto &t : o.tags)
      tags.emplace(t);
  }
  ~Rec() { std::cout << '~' << id << name; }
  const std::string &get() const { return name; }
};
int main() {
  Vec<std::string> v;
  for (int i = 0; i < 5; ++i)
    v.emplace(std::string(i + 1, char('a' + i)));
  v[1] += "!";
  v[0] = "zero";
  for (auto &s : v)
    std::cout << s << ' ';
  v.pop();
  std::cout << v.size() << v[3].size() << '\n';
  Vec<Rec> r;
  r.emplace(1, "one").tags.emplace("t1");
  r.emplace(2, "two");
  r.emplace(3, "three");
  std::cout << '\n';
  std::string *n = &r[1].name;
  *n += "2";
  r[2].id = 7;
  std::cout << r[1].get() << r[2].id << r[0].tags[0] << (r.end() - r.begin())
            << '\n';
  Rec *q = r.begin();
  ++q;
  std::cout << q->name << (&r[1] == q) << (n == &q->name) << '\n';
  alignas(std::string) unsigned char buf[sizeof(std::string) * 2];
  auto *s = new (buf) std::string("first");
  auto *t = new (buf + sizeof(std::string)) std::string("second");
  std::cout << *s
            << *std::launder(
                   reinterpret_cast<std::string *>(buf + sizeof(std::string)))
            << (t - s) << (static_cast<void *>(s) == buf) << '\n';
  using Str = std::string;
  s->~Str();
  t->~Str();
  void *m = std::malloc(sizeof(Rec));
  Rec *x = new (m) Rec(9, "nine");
  x->name += "9";
  std::cout << x->get();
  x->~Rec();
  std::free(m);
  std::cout << '\n';
}
