#include <cstdio>
#include <map>
#include <memory>
#include <string>
#include <vector>
// pimpl, trees, observers, maps of pointers
class W {
  struct I;
  std::unique_ptr<I> p;

public:
  W(int);
  ~W();
  W(W &&);
  int get() const;
};
struct W::I {
  int v;
  ~I() { printf("~I%d ", v); }
};
W::W(int v) : p(new I{v}) {}
W::~W() = default;
W::W(W &&) = default;
int W::get() const { return p ? p->v : -1; }
struct T {
  int k;
  std::unique_ptr<T> l, r;
  T(int k) : k(k) {}
};
void ins(std::unique_ptr<T> &t, int k) {
  if (!t)
    t = std::make_unique<T>(k);
  else if (k < t->k)
    ins(t->l, k);
  else
    ins(t->r, k);
}
int sum(const T *t) { return t ? t->k + sum(t->l.get()) + sum(t->r.get()) : 0; }
void walk(const std::unique_ptr<T> &t) {
  if (t) {
    walk(t->l);
    printf("%d ", t->k);
    walk(t->r);
  }
}
struct Obs {
  virtual void on(int) = 0;
  virtual ~Obs() {}
};
struct Sub {
  std::vector<std::weak_ptr<Obs>> o;
  void fire(int x) {
    for (auto &w : o)
      if (auto s = w.lock())
        s->on(x);
      else
        printf("gone ");
  }
};
struct P : Obs {
  std::string n;
  int t = 0;
  P(std::string n) : n(n) {}
  void on(int x) override {
    t += x;
    printf("%s%d ", n.c_str(), t);
  }
  ~P() { printf("~P%s ", n.c_str()); }
};
struct L {
  int v;
  std::unique_ptr<L> next;
};
struct S {
  std::shared_ptr<std::string> s;
  int n;
};
int main() {
  {
    W a(3);
    W b = std::move(a);
    printf("%d %d ", a.get(), b.get());
  }
  printf("\n");
  {
    std::unique_ptr<T> t;
    for (int k : {5, 2, 8, 1, 9})
      ins(t, k);
    walk(t);
    printf("%d ", sum(t.get()));
    auto x = std::move(t->l);
    printf("%d", sum(t.get()));
  }
  printf("\n");
  {
    Sub s;
    auto a = std::make_shared<P>("a");
    s.o.push_back(a);
    {
      auto b = std::make_shared<P>("b");
      s.o.push_back(b);
      s.fire(1);
    }
    s.fire(2);
  }
  printf("\n");
  {
    std::unique_ptr<L> h;
    for (int i = 0; i < 3; i++) {
      auto n = std::make_unique<L>();
      n->v = i;
      n->next = std::move(h);
      h = std::move(n);
    }
    for (L *p = h.get(); p; p = p->next.get())
      printf("%d ", p->v);
    h = std::move(h->next);
    printf("%d", h->v);
  }
  printf("\n");
  {
    S a{std::make_shared<std::string>("hi"), 1};
    S b = a;
    b.s->append("!");
    printf("%s %ld ", a.s->c_str(), a.s.use_count());
    b = S{nullptr, 2};
    printf("%ld", a.s.use_count());
  }
  printf("\n");
  {
    std::map<std::string, std::shared_ptr<P>> m;
    m["x"] = std::make_shared<P>("x");
    m["x"]->on(4);
    m["x"] = nullptr;
    printf("%zu", m.size());
  }
  printf("\n");
}
