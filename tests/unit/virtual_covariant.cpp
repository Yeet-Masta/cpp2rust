#include <cstdio>
#include <map>
#include <string>
struct Node {
  virtual ~Node() {}
  virtual int eval() const = 0;
  virtual Node *clone() const = 0;
  virtual const std::string &label() const {
    static std::string s = "node";
    return s;
  }
};
struct Num : Node {
  int v;
  Num(int v) : v(v) {}
  int eval() const override { return v; }
  Num *clone() const override { return new Num(v); }
};
struct Bin : Node {
  Node *l, *r;
  char op;
  Bin(char o, Node *a, Node *b) : l(a), r(b), op(o) {}
  ~Bin() {
    delete l;
    delete r;
  }
  int eval() const override {
    switch (op) {
    case '+':
      return l->eval() + r->eval();
    case '*':
      return l->eval() * r->eval();
    default:
      return 0;
    }
  }
  Bin *clone() const override { return new Bin(op, l->clone(), r->clone()); }
  std::string lab = "bin";
  const std::string &label() const override { return lab; }
};
template <class D> struct CRTP {
  int call() { return static_cast<D *>(this)->impl() + 1; }
};
struct I1 : CRTP<I1> {
  int x = 4;
  int impl() { return x * x; }
};
template <class T> struct Handler {
  virtual T handle(T t) { return t; }
  T run(T t) { return handle(t) + handle(t); }
  virtual ~Handler() = default;
};
struct Dbl : Handler<int> {
  int handle(int t) override { return 2 * t; }
};
struct Cat : Handler<std::string> {
  std::string handle(std::string t) override { return t + "!"; }
};
struct Cmp {
  virtual bool operator()(int a, int b) const { return a < b; }
  virtual ~Cmp() {}
};
struct Rev : Cmp {
  bool operator()(int a, int b) const override { return a > b; }
};
bool ask(const Cmp &c, int a, int b) { return c(a, b); }
class Acc {
protected:
  int bal;
  virtual int fee() const { return 1; }

public:
  Acc(int b) : bal(b) {}
  virtual void wd(int x) { bal -= x + fee(); }
  int get() const { return bal; }
  void wd(double d) { bal -= (int)d; }
  virtual ~Acc() {}
};
class Sav : public Acc {
  int fee() const override { return 5; }

public:
  using Acc::Acc;
  void wd(int x) override {
    if (x > 10)
      Acc::wd(x);
    else
      bal -= 1;
  }
};
struct Log {
  static int cnt;
  Log() { cnt++; }
  Log(const Log &) { cnt++; }
  virtual ~Log() { cnt--; }
  virtual int id() { return 1; }
};
int Log::cnt = 0;
struct Log2 : Log {
  int id() override { return 2; }
};
int main() {
  Node *n = new Bin('+', new Num(3), new Bin('*', new Num(4), new Num(5)));
  Node *c = n->clone();
  printf("%d ", n->eval());
  delete n;
  printf("%d %s\n", c->eval(), c->label().c_str());
  Bin *b = static_cast<Bin *>(c);
  Bin *b2 = b->clone();
  printf("%c %d %s\n", b2->op, b2->l->eval(), b2->l->label().c_str());
  delete b2;
  delete c;
  I1 i;
  printf("%d\n", i.call());
  Dbl d;
  Cat k;
  printf("%d %s\n", d.run(3), k.run("a").c_str());
  Handler<int> &h = d;
  printf("%d\n", h.handle(5));
  Rev r;
  Cmp q;
  printf("%d %d\n", ask(r, 1, 2), ask(q, 1, 2));
  Sav s(100);
  Acc *a = &s;
  a->wd(20);
  a->wd(5);
  a->wd(2.5);
  printf("%d\n", a->get());
  {
    Log2 l;
    Log m = l;
    Log *p = &l;
    printf("%d %d %d\n", Log::cnt, p->id(), m.id());
    Log2 arr[3];
    Log &z = arr[1];
    printf("%d %d\n", Log::cnt, z.id());
  }
  printf("%d\n", Log::cnt);
  std::map<int, Node *> mm;
  mm[1] = new Num(9);
  printf("%d\n", mm[1]->eval());
  delete mm[1];
}
