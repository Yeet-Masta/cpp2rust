// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <functional>
#include <iostream>
#include <iterator>
#include <list>
#include <locale>
#include <map>
#include <memory>
#include <numeric>
#include <optional>
#include <sstream>
#include <string>
#include <string_view>
#include <vector>
using namespace std::string_literals;
using namespace std::string_view_literals;
class Json {
public:
  using Arr = std::vector<Json>;
  using Obj = std::map<std::string, Json, std::less<>>;

private:
  enum K { N, B, D, S, A, O } k_ = N;
  union {
    bool b_;
    double d_;
    std::string *s_;
    Arr *a_;
    Obj *o_;
  };
  void kill() {
    if (k_ == S)
      delete s_;
    else if (k_ == A)
      delete a_;
    else if (k_ == O)
      delete o_;
    k_ = N;
  }

public:
  Json() : d_(0) {}
  Json(std::nullptr_t) : Json() {}
  Json(bool b) : k_(B), b_(b) {}
  Json(double d) : k_(D), d_(d) {}
  Json(int i) : Json(double(i)) {}
  Json(const char *s) : Json(std::string(s)) {}
  Json(std::string s) : k_(S), s_(new std::string(std::move(s))) {}
  Json(Arr a) : k_(A), a_(new Arr(std::move(a))) {}
  Json(Obj o) : k_(O), o_(new Obj(std::move(o))) {}
  Json(const Json &j) : k_(j.k_), d_(0) {
    switch (k_) {
    case S:
      s_ = new std::string(*j.s_);
      break;
    case A:
      a_ = new Arr(*j.a_);
      break;
    case O:
      o_ = new Obj(*j.o_);
      break;
    case B:
      b_ = j.b_;
      break;
    default:
      d_ = j.d_;
    }
  }
  Json(Json &&j) noexcept : k_(N), d_(0) { swap(j); }
  Json &operator=(Json j) noexcept {
    swap(j);
    return *this;
  }
  ~Json() { kill(); }
  void swap(Json &j) noexcept {
    char t[sizeof(d_)];
    std::swap(k_, j.k_);
    std::copy_n(reinterpret_cast<char *>(&d_), sizeof t, t);
    d_ = j.d_;
    std::copy_n(t, sizeof t, reinterpret_cast<char *>(&j.d_));
  }
};
class Doc {
  struct Impl;
  std::unique_ptr<Impl> p_;

public:
  Doc();
  ~Doc();
  Doc(Doc &&) noexcept;
  Doc &add(std::string_view);
  std::string str() const;
};
struct Doc::Impl {
  std::list<std::string> lines;
};
Doc::Doc() : p_(std::make_unique<Impl>()) {}
Doc::~Doc() = default;
Doc::Doc(Doc &&) noexcept = default;
Doc &Doc::add(std::string_view s) {
  p_->lines.emplace_back(s);
  return *this;
}
std::string Doc::str() const {
  return std::accumulate(p_->lines.begin(), p_->lines.end(), ""s,
                         [](std::string a, const std::string &b) {
                           return a.empty() ? b : std::move(a) + '|' + b;
                         });
}
template <class Derived> struct Counted {
  static inline int alive = 0;
  Counted() { ++alive; }
  Counted(const Counted &) { ++alive; }
  ~Counted() { --alive; }
  const Derived &self() const { return static_cast<const Derived &>(*this); }
  std::string tag() const { return "<" + self().name() + ">"; }
};
struct W1 : Counted<W1> {
  std::string name() const { return "w1"; }
};
struct W2 : Counted<W2> {
  std::string name() const { return "w2"; }
};
struct Money {
  long c;
};
std::istream &operator>>(std::istream &is, Money &m) {
  char d;
  long w, f;
  if (is >> d >> w && d == '$' && is.get() == '.' && is >> f)
    m.c = w * 100 + f;
  else
    is.setstate(std::ios::failbit);
  return is;
}
template <class It, class F> auto group(It b, It e, F f) {
  std::map<std::invoke_result_t<F, decltype(*b)>,
           std::vector<typename std::iterator_traits<It>::value_type>>
      m;
  for (; b != e; ++b)
    m[f(*b)].push_back(*b);
  return m;
}
std::optional<std::pair<std::string_view, std::string_view>>
kv(std::string_view s) {
  auto p = s.find('=');
  if (p == s.npos)
    return {};
  return std::pair{s.substr(0, p), s.substr(p + 1)};
}
int main() {
  Doc d;
  Doc e = std::move(d.add("a").add("bb"sv));
  std::cout << e.str() << '\n';
  {
    W1 a;
    W1 b = a;
    W2 c;
    std::cout << a.tag() << c.tag() << W1::alive << W2::alive << '\n';
  }
  std::cout << W1::alive << '\n';
  std::istringstream is("$3.25 $4.10 x");
  Money m;
  long t = 0;
  while (is >> m)
    t += m.c;
  std::cout << t << is.eof() << is.fail() << '\n';
  std::vector<std::string> ws{"apple", "bob", "cat", "alice", "bed"};
  for (auto &[k, v] :
       group(ws.begin(), ws.end(), [](const std::string &s) { return s[0]; })) {
    std::cout << k << ':';
    std::copy(v.begin(), v.end(),
              std::ostream_iterator<std::string>(std::cout, ","));
  }
  std::cout << '\n';
  if (auto r = kv("key=val"))
    std::cout << r->first << '/' << r->second << kv("zz").has_value() << '\n';
  Json j(Json::Obj{{"a", 1}, {"b", Json::Arr{true, "x", nullptr}}});
  Json k = j;
  k = Json(4.5);
  j = k;
  std::vector<int> v(10);
  std::generate(v.begin(), v.end(),
                [n = 0]() mutable { return n = n * 3 % 7 + 1; });
  std::nth_element(v.begin(), v.begin() + 5, v.end());
  std::cout << v[5] << ' ';
  std::partial_sort(v.begin(), v.begin() + 3, v.end(), std::greater<>());
  std::cout << v[0] << v[1] << v[2] << ' '
            << std::inner_product(v.begin(), v.end(), v.begin(), 0) << '\n';
  std::string s = "Hello, World";
  std::transform(s.begin(), s.end(), s.begin(),
                 [](unsigned char c) { return std::toupper(c); });
  std::rotate(s.begin(), s.begin() + 7, s.end());
  std::cout << s << std::count_if(s.begin(), s.end(), [](char c) {
    return c == 'L';
  }) << '\n';
}
