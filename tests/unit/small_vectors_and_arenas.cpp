// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Containers with inline storage, an intrusive list and an arena.

#include <cassert>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <initializer_list>
#include <iterator>
#include <memory>
#include <new>
#include <stdexcept>
#include <type_traits>
#include <utility>

template <class T, std::size_t N> class SmallVec {
  alignas(T) unsigned char buf_[N * sizeof(T)];
  T *data_ = reinterpret_cast<T *>(buf_);
  std::size_t size_ = 0, cap_ = N;
  bool inline_() const { return data_ == reinterpret_cast<const T *>(buf_); }
  void grow(std::size_t cap) {
    T *p = static_cast<T *>(
        ::operator new(cap * sizeof(T), std::align_val_t(alignof(T))));
    std::uninitialized_move(begin(), end(), p);
    std::destroy(begin(), end());
    release();
    data_ = p;
    cap_ = cap;
  }
  void release() {
    if (!inline_())
      ::operator delete(data_, std::align_val_t(alignof(T)));
  }

public:
  using value_type = T;
  using iterator = T *;
  using const_iterator = const T *;
  SmallVec() = default;
  SmallVec(std::initializer_list<T> l) {
    for (auto &x : l)
      push_back(x);
  }
  SmallVec(const SmallVec &o) {
    for (auto &x : o)
      push_back(x);
  }
  SmallVec(SmallVec &&o) noexcept(std::is_nothrow_move_constructible_v<T>) {
    if (o.inline_()) {
      std::uninitialized_move(o.begin(), o.end(), data_);
      size_ = o.size_;
      o.clear();
    } else {
      data_ = std::exchange(o.data_, reinterpret_cast<T *>(o.buf_));
      size_ = std::exchange(o.size_, 0);
      cap_ = std::exchange(o.cap_, N);
    }
  }
  SmallVec &operator=(SmallVec o) {
    this->~SmallVec();
    ::new (this) SmallVec(std::move(o));
    return *this;
  }
  ~SmallVec() {
    clear();
    release();
  }
  template <class... A> T &emplace_back(A &&...a) {
    if (size_ == cap_)
      grow(cap_ * 2);
    return *::new (static_cast<void *>(data_ + size_++))
        T(std::forward<A>(a)...);
  }
  void push_back(const T &x) { emplace_back(x); }
  void push_back(T &&x) { emplace_back(std::move(x)); }
  void pop_back() { data_[--size_].~T(); }
  void clear() {
    while (size_)
      pop_back();
  }
  T *begin() { return data_; }
  T *end() { return data_ + size_; }
  const T *begin() const { return data_; }
  const T *end() const { return data_ + size_; }
  T &operator[](std::size_t i) {
    if (i >= size_)
      throw std::out_of_range("SmallVec");
    return data_[i];
  }
  std::size_t size() const { return size_; }
  bool is_inline() const { return inline_(); }
};
struct Hook {
  Hook *prev = this, *next = this;
  void link(Hook *at) {
    prev = at->prev;
    next = at;
    prev->next = next->prev = this;
  }
  void unlink() {
    prev->next = next;
    next->prev = prev;
    prev = next = this;
  }
};
struct Job : Hook {
  int id;
  explicit Job(int i) : id(i) {}
  ~Job() { unlink(); }
};
template <class T> class IList {
  Hook head_;

public:
  struct It {
    Hook *h;
    T &operator*() const { return *static_cast<T *>(h); }
    It &operator++() {
      h = h->next;
      return *this;
    }
    bool operator!=(It o) const { return h != o.h; }
  };
  void push(T &t) { t.link(&head_); }
  It begin() { return {head_.next}; }
  It end() { return {&head_}; }
};
template <class T, int N> class Arena {
  union Slot {
    Slot *next;
    alignas(T) char mem[sizeof(T)];
  };
  Slot slots_[N];
  Slot *free_ = nullptr;
  int used_ = 0;

public:
  Arena() {
    for (auto &s : slots_) {
      s.next = free_;
      free_ = &s;
    }
  }
  template <class... A> T *make(A &&...a) {
    if (!free_)
      throw std::bad_alloc();
    Slot *s = free_;
    free_ = s->next;
    ++used_;
    return ::new (s->mem) T(std::forward<A>(a)...);
  }
  void drop(T *t) {
    t->~T();
    Slot *s = reinterpret_cast<Slot *>(t);
    s->next = free_;
    free_ = s;
    --used_;
  }
  int used() const { return used_; }
};
struct Str {
  char *p;
  Str(const char *s) : p(strdup(s)) {}
  Str(const Str &o) : Str(o.p) {}
  Str(Str &&o) noexcept : p(std::exchange(o.p, nullptr)) {}
  Str &operator=(Str o) {
    std::swap(p, o.p);
    return *this;
  }
  ~Str() { free(p); }
};
int main() {
  SmallVec<Str, 2> v{"a", "b"};
  printf("%d ", v.is_inline());
  v.push_back("c");
  v.emplace_back("dd");
  auto w = v;
  auto m = std::move(v);
  printf("%d %zu %zu\n", m.is_inline(), m.size(), v.size());
  v = w;
  v[1] = Str("zz");
  for (auto &s : v)
    printf("%s ", s.p);
  SmallVec<Str, 2> one{"q"};
  v = std::move(one);
  printf("| %zu %s\n", v.size(), v[0].p);
  try {
    v[7];
  } catch (const std::out_of_range &e) {
    printf("%s\n", e.what());
  }
  Arena<Job, 3> a;
  IList<Job> l;
  Job *j[3];
  for (int i = 0; i < 3; ++i)
    l.push(*(j[i] = a.make(i)));
  try {
    a.make(9);
  } catch (std::bad_alloc &) {
    printf("full %d\n", a.used());
  }
  a.drop(j[1]);
  l.push(*a.make(7));
  for (auto &x : l)
    printf("%d ", x.id);
  printf("%d\n", a.used());
}
