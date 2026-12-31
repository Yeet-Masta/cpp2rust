// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>
#include <cassert>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <memory>
#include <memory_resource>
#include <new>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>
class Arena {
  struct Block {
    Block *next;
    size_t used, cap;
    alignas(std::max_align_t) unsigned char data[1];
  };
  Block *h_ = nullptr;
  struct Fin {
    void (*f)(void *);
    void *p;
    Fin *next;
  };
  Fin *fin_ = nullptr;
  void *raw(size_t n, size_t al) {
    if (h_) {
      size_t o = (h_->used + al - 1) & ~(al - 1);
      if (o + n <= h_->cap) {
        h_->used = o + n;
        return h_->data + o;
      }
    }
    size_t cap = std::max<size_t>(n + al, 256);
    auto *b = static_cast<Block *>(std::malloc(sizeof(Block) + cap));
    if (!b)
      throw std::bad_alloc();
    b->next = h_;
    b->used = 0;
    b->cap = cap;
    h_ = b;
    return raw(n, al);
  }

public:
  Arena() = default;
  Arena(const Arena &) = delete;
  ~Arena() {
    for (; fin_; fin_ = fin_->next)
      fin_->f(fin_->p);
    while (h_)
      std::free(std::exchange(h_, h_->next));
  }
  template <class T, class... A> T *make(A &&...a) {
    T *p = new (raw(sizeof(T), alignof(T))) T(std::forward<A>(a)...);
    if constexpr (!std::is_trivially_destructible_v<T>)
      fin_ = new (raw(sizeof(Fin), alignof(Fin)))
          Fin{[](void *q) { static_cast<T *>(q)->~T(); }, p, fin_};
    return p;
  }
};
struct Noisy {
  int id;
  std::string s;
  Noisy(int i, std::string s) : id(i), s(std::move(s)) {}
  ~Noisy() { std::cout << '~' << id << s << ' '; }
};
template <class T> class Pool {
  union Slot {
    T v;
    Slot *next;
    Slot() : next(nullptr) {}
    ~Slot() {}
  };
  std::vector<std::unique_ptr<Slot[]>> chunks_;
  Slot *free_ = nullptr;

public:
  struct Del {
    Pool *p;
    void operator()(T *t) const {
      t->~T();
      auto *s = reinterpret_cast<Slot *>(t);
      s->next = p->free_;
      p->free_ = s;
    }
  };
  using Ptr = std::unique_ptr<T, Del>;
  template <class... A> Ptr get(A &&...a) {
    if (!free_) {
      chunks_.push_back(std::make_unique<Slot[]>(4));
      for (int i = 0; i < 4; ++i) {
        auto &s = chunks_.back()[i];
        s.next = free_;
        free_ = &s;
      }
    }
    Slot *s = free_;
    free_ = s->next;
    return Ptr(new (&s->v) T(std::forward<A>(a)...), Del{this});
  }
  size_t chunks() const { return chunks_.size(); }
};
class Any {
  struct Base {
    virtual ~Base() = default;
    virtual Base *clone(void *) const = 0;
    virtual const std::type_info &type() const = 0;
  };
  template <class T> struct Model final : Base {
    T v;
    explicit Model(T v) : v(std::move(v)) {}
    Base *clone(void *b) const override {
      return sizeof(Model) <= 32 ? new (b) Model(v) : new Model(v);
    }
    const std::type_info &type() const override { return typeid(T); }
  };
  alignas(8) std::byte buf_[32];
  Base *p_ = nullptr;
  bool local() const { return reinterpret_cast<const std::byte *>(p_) == buf_; }
  void reset() {
    if (!p_)
      return;
    if (local())
      p_->~Base();
    else
      delete p_;
    p_ = nullptr;
  }

public:
  Any() = default;
  template <class T,
            class = std::enable_if_t<!std::is_same_v<std::decay_t<T>, Any>>>
  Any(T &&v) {
    using M = Model<std::decay_t<T>>;
    if constexpr (sizeof(M) <= sizeof buf_)
      p_ = new (buf_) M(std::forward<T>(v));
    else
      p_ = new M(std::forward<T>(v));
  }
  Any(const Any &o) : p_(o.p_ ? o.p_->clone(buf_) : nullptr) {}
  Any &operator=(const Any &o) {
    if (this != &o) {
      reset();
      p_ = o.p_ ? o.p_->clone(buf_) : nullptr;
    }
    return *this;
  }
  ~Any() { reset(); }
  template <class T> T *get() {
    return p_ && p_->type() == typeid(T) ? &static_cast<Model<T> *>(p_)->v
                                         : nullptr;
  }
};
template <class T, class D = std::default_delete<T>> class Shared {
  struct C {
    int n;
    D d;
  };
  T *p_ = nullptr;
  C *c_ = nullptr;

public:
  explicit Shared(T *p, D d = {}) : p_(p), c_(new C{1, d}) {}
  Shared(const Shared &o) : p_(o.p_), c_(o.c_) { ++c_->n; }
  Shared(Shared &&o) noexcept {
    std::swap(p_, o.p_);
    std::swap(c_, o.c_);
  }
  Shared &operator=(Shared o) noexcept {
    std::swap(p_, o.p_);
    std::swap(c_, o.c_);
    return *this;
  }
  ~Shared() {
    if (c_ && --c_->n == 0) {
      c_->d(p_);
      delete c_;
    }
  }
  T *operator->() const { return p_; }
  int count() const { return c_->n; }
};
int main() {
  {
    Arena a;
    auto *n = a.make<Noisy>(1, "one");
    auto *arr = a.make<std::array<int, 60>>();
    (*arr)[59] = 5;
    a.make<Noisy>(2, "two");
    auto *d = a.make<double>(2.5);
    std::cout << n->s << (*arr)[59] << *d
              << (reinterpret_cast<std::uintptr_t>(d) % alignof(double))
              << '\n';
  }
  std::cout << '\n';
  {
    Pool<Noisy> p;
    auto x = p.get(3, "x");
    {
      auto y = p.get(4, "y");
    }
    auto z = p.get(5, "z");
    std::cout << p.chunks() << x->s << z->s << '\n';
  }
  std::cout << '\n';
  Any a = 5, b = std::string("a long string that is on the heap for sure"),
      c = b;
  *c.get<std::string>() += "!";
  a = c;
  std::cout << a.get<std::string>()->size() << (b.get<int>() == nullptr)
            << b.get<std::string>()->back() << '\n';
  {
    auto del = [](Noisy *n) {
      std::cout << "del";
      delete n;
    };
    Shared<Noisy, decltype(del)> s(new Noisy(6, "s"), del), t = s;
    auto u = std::move(s);
    t = u;
    std::cout << t.count() << u->id << '\n';
  }
  std::cout << '\n';
  std::byte raw[16];
  std::uint32_t v = 0x01020304;
  std::memcpy(raw + 1, &v, 4);
  std::uint16_t h;
  std::memcpy(&h, raw + 1, 2);
  std::cout << std::hex << h << std::to_integer<int>(raw[4] | std::byte{0xF0})
            << '\n';
}
