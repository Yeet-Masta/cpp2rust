// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A registry with type erasure, and maps of values that only move.
// Type erasure with a small buffer, intrusive lists, expression templates,
// pimpl.
#include <cassert>
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <exception>
#include <functional>
#include <initializer_list>
#include <iterator>
#include <memory>
#include <new>
#include <sstream>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <typeindex>
#include <typeinfo>
#include <unordered_map>
#include <utility>
#include <vector>
template <class Sig, std::size_t Size = 32> class InplaceFunction;
template <class R, class... A, std::size_t Size>
class InplaceFunction<R(A...), Size> {
  using Invoke = R (*)(void *, A &&...);
  using Manage = void (*)(void *, void *, int);
  alignas(std::max_align_t) unsigned char buffer_[Size];
  Invoke invoke_ = nullptr;
  Manage manage_ = nullptr;

public:
  InplaceFunction() = default;
  template <class F, class D = std::decay_t<F>,
            class = std::enable_if_t<!std::is_same_v<D, InplaceFunction>>>
  InplaceFunction(F &&f) {
    static_assert(sizeof(D) <= Size);
    ::new (static_cast<void *>(buffer_)) D(std::forward<F>(f));
    invoke_ = [](void *p, A &&...args) -> R {
      return (*static_cast<D *>(p))(std::forward<A>(args)...);
    };
    manage_ = [](void *to, void *from, int op) {
      if (op == 0)
        ::new (to) D(*static_cast<const D *>(from));
      else
        static_cast<D *>(to)->~D();
    };
  }
  InplaceFunction(const InplaceFunction &o)
      : invoke_(o.invoke_), manage_(o.manage_) {
    if (manage_)
      manage_(buffer_, const_cast<unsigned char *>(o.buffer_), 0);
  }
  InplaceFunction &operator=(InplaceFunction o) {
    this->~InplaceFunction();
    ::new (this) InplaceFunction(o);
    return *this;
  }
  ~InplaceFunction() {
    if (manage_)
      manage_(buffer_, nullptr, 1);
  }
  R operator()(A... args) { return invoke_(buffer_, std::forward<A>(args)...); }
  explicit operator bool() const { return invoke_; }
};
struct Hook {
  Hook *prev = this, *next = this;
  ~Hook() { unlink(); }
  void unlink() {
    prev->next = next;
    next->prev = prev;
    prev = next = this;
  }
  void before(Hook &h) {
    prev = h.prev;
    next = &h;
    h.prev->next = this;
    h.prev = this;
  }
};
struct Task : Hook {
  std::string name;
  int priority;
  Task(std::string n, int p) : name(std::move(n)), priority(p) {}
};
class TaskList {
  Hook head_;

public:
  struct iterator {
    using iterator_category = std::bidirectional_iterator_tag;
    using value_type = Task;
    using difference_type = std::ptrdiff_t;
    using pointer = Task *;
    using reference = Task &;
    Hook *h;
    Task &operator*() const { return static_cast<Task &>(*h); }
    Task *operator->() const { return static_cast<Task *>(h); }
    iterator &operator++() {
      h = h->next;
      return *this;
    }
    iterator operator++(int) {
      auto c = *this;
      ++*this;
      return c;
    }
    iterator &operator--() {
      h = h->prev;
      return *this;
    }
    bool operator==(iterator o) const { return h == o.h; }
    bool operator!=(iterator o) const { return h != o.h; }
  };
  void push(Task &t) {
    auto it = begin();
    while (it != end() && it->priority >= t.priority)
      ++it;
    t.before(*it.h);
  }
  iterator begin() { return {head_.next}; }
  iterator end() { return {&head_}; }
};
template <class E> struct Expr {
  const E &self() const { return static_cast<const E &>(*this); }
  double operator[](std::size_t i) const { return self()[i]; }
};
struct Vec : Expr<Vec> {
  std::vector<double> v;
  Vec(std::initializer_list<double> l) : v(l) {}
  template <class E> Vec(const Expr<E> &e) : v(3) {
    for (std::size_t i = 0; i < 3; ++i)
      v[i] = e.self()[i];
  }
  double operator[](std::size_t i) const { return v[i]; }
};
template <class L, class R, class Op> struct Binary : Expr<Binary<L, R, Op>> {
  const L &l;
  const R &r;
  Binary(const L &l, const R &r) : l(l), r(r) {}
  double operator[](std::size_t i) const { return Op{}(l[i], r[i]); }
};
template <class L, class R> auto operator+(const Expr<L> &l, const Expr<R> &r) {
  return Binary<L, R, std::plus<>>(l.self(), r.self());
}
template <class L, class R> auto operator*(const Expr<L> &l, const Expr<R> &r) {
  return Binary<L, R, std::multiplies<>>(l.self(), r.self());
}
class Registry {
  struct Entry {
    virtual ~Entry() = default;
    virtual std::string describe() const = 0;
  };
  template <class T> struct Typed : Entry {
    T value;
    template <class... A>
    explicit Typed(A &&...a) : value(std::forward<A>(a)...) {}
    std::string describe() const override {
      std::ostringstream os;
      os << sizeof(T) % 1000 * 0 << ':' << value;
      return os.str();
    }
  };
  std::unordered_map<std::type_index, std::unique_ptr<Entry>> entries_;

public:
  template <class T, class... A> T &emplace(A &&...a) {
    auto e = std::make_unique<Typed<T>>(std::forward<A>(a)...);
    T &ref = e->value;
    entries_[typeid(T)] = std::move(e);
    return ref;
  }
  template <class T> T &get() {
    auto it = entries_.find(typeid(T));
    if (it == entries_.end())
      throw std::out_of_range("no such entry");
    return dynamic_cast<Typed<T> &>(*it->second).value;
  }
  template <class T> std::string describe() {
    return entries_.at(typeid(T))->describe();
  }
};
class Widget {
  struct Impl;
  std::unique_ptr<Impl> impl_;

public:
  Widget();
  ~Widget();
  Widget(Widget &&) noexcept;
  int poke();
};
struct Widget::Impl {
  int count = 40;
};
Widget::Widget() : impl_(new Impl) {}
Widget::~Widget() = default;
Widget::Widget(Widget &&) noexcept = default;
int Widget::poke() { return ++impl_->count; }
int main() {
  int base = 10;
  std::string tag = "t";
  InplaceFunction<int(int), 48> f = [&base](int x) { return base += x; };
  InplaceFunction<int(int), 48> g = [tag](int x) {
    return x * (int)tag.size();
  };
  auto h = g;
  printf("%d %d ", f(1), h(7));
  f = h;
  printf("%d %d\n", f(9), (bool)InplaceFunction<void()>{});
  Task a("a", 1), c("c", 3);
  {
    TaskList list;
    list.push(a);
    Task b("b", 2);
    list.push(b);
    list.push(c);
    for (auto &t : list)
      printf("%s", t.name.c_str());
    b.unlink();
    printf(" %td %s\n", std::distance(list.begin(), list.end()),
           std::prev(list.end())->name.c_str());
    a.unlink();
    c.unlink();
  }
  Vec x{1, 2, 3}, y{4, 5, 6};
  Vec z = x + y * x;
  printf("%.0f %.0f %.0f\n", z[0], z[1], z[2]);
  Registry r;
  r.emplace<std::string>(3, 'q');
  r.emplace<int>(5) += 2;
  printf("%s %d %s\n", r.get<std::string>().c_str(), r.get<int>(),
         r.describe<int>().c_str());
  try {
    r.get<double>();
  } catch (const std::logic_error &e) {
    printf("%s\n", e.what());
  }
  Widget w;
  w.poke();
  Widget w2(std::move(w));
  printf("%d\n", w2.poke());
}
