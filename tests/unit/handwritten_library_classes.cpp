// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A vector, a function, a shared pointer and a tuple that the program defines.

#include <csetjmp>
#include <csignal>
#include <cstdarg>
#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <initializer_list>
#include <iterator>
#include <new>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <typeinfo>
#include <utility>
// hand-written vector / any / function / shared_ptr / tuple
namespace my {
template <class T> class vec {
  T *b = nullptr, *e = nullptr, *c = nullptr;
  static T *raw(size_t n) {
    return static_cast<T *>(::operator new(n * sizeof(T)));
  }
  void grow() {
    size_t n = size(), k = n ? 2 * n : 2;
    T *p = raw(k), *q = p;
    try {
      for (T *i = b; i != e; ++i, ++q)
        ::new ((void *)q) T(std::move_if_noexcept(*i));
    } catch (...) {
      while (q != p)
        (--q)->~T();
      ::operator delete(p);
      throw;
    }
    clear();
    ::operator delete(b);
    b = p;
    e = q;
    c = p + k;
  }

public:
  using value_type = T;
  using iterator = T *;
  vec() = default;
  vec(std::initializer_list<T> l) {
    for (auto &x : l)
      push_back(x);
  }
  vec(const vec &o) {
    b = e = raw(o.size());
    c = b + o.size();
    for (auto &x : o)
      ::new ((void *)e++) T(x);
  }
  vec(vec &&o) noexcept
      : b(std::exchange(o.b, nullptr)), e(std::exchange(o.e, nullptr)),
        c(std::exchange(o.c, nullptr)) {}
  vec &operator=(vec o) noexcept {
    swap(o);
    return *this;
  }
  ~vec() {
    clear();
    ::operator delete(b);
  }
  void swap(vec &o) noexcept {
    std::swap(b, o.b);
    std::swap(e, o.e);
    std::swap(c, o.c);
  }
  void clear() {
    while (e != b)
      (--e)->~T();
  }
  template <class... A> T &emplace_back(A &&...a) {
    if (e == c)
      grow();
    return *::new ((void *)e++) T(std::forward<A>(a)...);
  }
  void push_back(const T &x) {
    if (e == c) {
      T t(x);
      emplace_back(std::move(t));
    } else
      emplace_back(x);
  }
  size_t size() const { return e - b; }
  T &operator[](size_t i) { return b[i]; }
  T *begin() { return b; }
  T *end() { return e; }
  const T *begin() const { return b; }
  const T *end() const { return e; }
  iterator erase(iterator i) {
    for (auto j = i + 1; j != e; ++j)
      j[-1] = std::move(*j);
    (--e)->~T();
    return i;
  }
};
template <class> class fn;
template <class R, class... A> class fn<R(A...)> {
  static constexpr size_t N = 3 * sizeof(void *);
  struct VT {
    R (*call)(void *, A &&...);
    void (*copy)(void *, const void *);
    void (*destroy)(void *);
  };
  alignas(std::max_align_t) unsigned char buf[N];
  const VT *vt = nullptr;
  template <class F> static constexpr bool small = sizeof(F) <= N;
  template <class F> static F *get(void *p) {
    if constexpr (small<F>)
      return reinterpret_cast<F *>(p);
    else
      return *reinterpret_cast<F **>(p);
  }
  template <class F> static const VT *table() {
    static const VT t{[](void *p, A &&...a) -> R {
                        return (*get<F>(p))(std::forward<A>(a)...);
                      },
                      [](void *d, const void *s) {
                        if constexpr (small<F>)
                          new (d) F(*get<F>(const_cast<void *>(s)));
                        else
                          new (d) F *(new F(*get<F>(const_cast<void *>(s))));
                      },
                      [](void *p) {
                        if constexpr (small<F>)
                          get<F>(p)->~F();
                        else
                          delete get<F>(p);
                      }};
    return &t;
  }

public:
  fn() = default;
  template <class F,
            class = std::enable_if_t<!std::is_same_v<std::decay_t<F>, fn>>>
  fn(F &&f) : vt(table<std::decay_t<F>>()) {
    using D = std::decay_t<F>;
    if constexpr (small<D>)
      new (buf) D(std::forward<F>(f));
    else
      new (buf) D *(new D(std::forward<F>(f)));
  }
  fn(const fn &o) : vt(o.vt) {
    if (vt)
      vt->copy(buf, o.buf);
  }
  fn &operator=(const fn &o) {
    if (this != &o) {
      this->~fn();
      new (this) fn(o);
    }
    return *this;
  }
  ~fn() {
    if (vt)
      vt->destroy(buf);
  }
  R operator()(A... a) const {
    if (!vt)
      throw std::logic_error("empty");
    return vt->call(const_cast<unsigned char *>(buf), std::forward<A>(a)...);
  }
  explicit operator bool() const { return vt; }
};
struct CB {
  long n;
  virtual ~CB() {}
  virtual void kill() = 0;
  CB() : n(1) {}
};
template <class T> class rc {
  template <class U> struct P : CB {
    U *p;
    explicit P(U *q) : p(q) {}
    void kill() override { delete p; }
  };
  T *p = nullptr;
  CB *cb = nullptr;
  template <class> friend class rc;

public:
  rc() = default;
  template <class U> explicit rc(U *q) : p(q), cb(new P<U>(q)) {}
  rc(const rc &o) : p(o.p), cb(o.cb) {
    if (cb)
      ++cb->n;
  }
  template <class U, class = std::enable_if_t<std::is_convertible_v<U *, T *>>>
  rc(const rc<U> &o) : p(o.p), cb(o.cb) {
    if (cb)
      ++cb->n;
  }
  rc &operator=(rc o) {
    std::swap(p, o.p);
    std::swap(cb, o.cb);
    return *this;
  }
  ~rc() {
    if (cb && !--cb->n) {
      cb->kill();
      delete cb;
    }
  }
  T *operator->() const { return p; }
  T &operator*() const { return *p; }
  long use() const { return cb ? cb->n : 0; }
};
template <size_t I, class T> struct leaf {
  T v;
};
template <class S, class... T> struct tup_;
template <size_t... I, class... T>
struct tup_<std::index_sequence<I...>, T...> : leaf<I, T>... {
  constexpr tup_(T... t) : leaf<I, T>{std::move(t)}... {}
  template <class F> decltype(auto) apply(F &&f) {
    return f(static_cast<leaf<I, T> &>(*this).v...);
  }
};
template <class... T> using tup = tup_<std::index_sequence_for<T...>, T...>;
template <size_t I, class T> T &get(leaf<I, T> &l) { return l.v; }
} // namespace my
struct Tr {
  static int live, throws;
  int id;
  Tr(int i = 0) : id(i) { ++live; }
  Tr(const Tr &o) : id(o.id) {
    if (throws && !--throws)
      throw std::runtime_error("copy");
    ++live;
  }
  Tr &operator=(const Tr &) = default;
  ~Tr() { --live; }
};
int Tr::live, Tr::throws;
struct Shape {
  virtual ~Shape() { printf("~Shape "); }
  virtual double area() const = 0;
};
struct Sq : Shape {
  double s;
  explicit Sq(double x) : s(x) {}
  ~Sq() override { printf("~Sq "); }
  double area() const override { return s * s; }
};
static int vsum(const char *f, ...) {
  va_list ap;
  va_start(ap, f);
  int s = 0;
  for (; *f; ++f)
    s += *f == 'd'   ? va_arg(ap, int)
         : *f == 'f' ? (int)va_arg(ap, double)
                     : (int)strlen(va_arg(ap, const char *));
  va_end(ap);
  return s;
}
static volatile sig_atomic_t hits;
static jmp_buf jb;
int main() {
  {
    my::vec<Tr> v;
    for (int i = 0; i < 5; ++i)
      v.emplace_back(i);
    my::vec<Tr> w = v;
    w.erase(w.begin() + 1);
    printf("%zu %zu %d %d\n", v.size(), w.size(), w[1].id, Tr::live);
    Tr::throws = 3;
    try {
      my::vec<Tr> x = v;
      printf("no\n");
    } catch (std::exception &e) {
      printf("%s\n", e.what());
    }
    Tr::throws = 0;
    v = std::move(w);
    printf("%zu\n", v.size());
  }
  my::vec<std::string> s{"a", "bb", "ccc"};
  s.push_back(s[2]);
  s.push_back(s[0]);
  for (auto &x : s)
    printf("%s,", x.c_str());
  puts("");
  int k = 5;
  my::fn<int(int)> f = [&k](int x) { return x + k; }, g;
  std::string big(50, 'z');
  g = [big, k, t = std::string("t")](int x) {
    return (int)big.size() + k + x + (int)t.size();
  };
  auto h = g;
  g = f;
  k = 6;
  printf("%d %d %d\n", f(1), g(2), h(3));
  g = my::fn<int(int)>();
  try {
    g(1);
  } catch (std::exception &e) {
    printf("%s\n", e.what());
  }
  {
    my::rc<Sq> a(new Sq(3));
    my::rc<Shape> b = a, c;
    c = b;
    printf("%ld %.1f ", a.use(), c->area());
  }
  puts("");
  my::tup<int, std::string, double> t(1, "x", 2.5);
  my::get<1>(t) += "y";
  t.apply([](auto &...x) {
    printf("%zu ", sizeof...(x));
    ((void)x, ...);
  });
  printf("%s %g\n", my::get<1>(t).c_str(), my::get<2>(t));
  printf("%d\n", vsum("dfs", 3, 4.9, "hello"));
  std::signal(SIGUSR1, [](int) { ++hits; });
  std::raise(SIGUSR1);
  printf("%d\n", (int)hits);
  if (int r = setjmp(jb))
    printf("jmp %d\n", r);
  else
    longjmp(jb, 3);
}
