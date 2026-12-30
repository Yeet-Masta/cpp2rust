#include <cstdio>
#include <memory>
#include <string>
#include <vector>
struct A {
  int k;
  A(int k = 0) : k(k) { printf("A%d ", k); }
  ~A() { printf("~A%d ", k); }
};
struct Node {
  int v;
  std::shared_ptr<Node> next;
  std::weak_ptr<Node> prev;
  Node(int v) : v(v) {}
  ~Node() { printf("~N%d ", v); }
};
struct Base {
  virtual ~Base() { printf("~Base "); }
  virtual int f() const { return 1; }
};
struct Der : Base {
  int x = 5;
  ~Der() { printf("~Der "); }
  int f() const override { return x; }
};
void by(std::shared_ptr<A> p) { printf("c%ld ", p.use_count()); }
std::shared_ptr<A> mk(int i) {
  auto p = std::make_shared<A>(i);
  return p;
}
int main() {
  {
    std::shared_ptr<A> p(new A(1));
    auto q = p;
    printf("%ld %d ", p.use_count(), q->k);
    by(p);
    by(std::move(q));
    printf("%ld %d ", p.use_count(), q == nullptr);
    p = mk(2);
    printf("%d ", (*p).k);
    p.reset();
    printf("%d ", (bool)p);
    p.reset(new A(3));
    if (p)
      printf("yes ");
  }
  printf("\n");
  {
    auto a = std::make_shared<Node>(1);
    a->next = std::make_shared<Node>(2);
    a->next->prev = a;
    printf("%ld %ld ", a.use_count(), a->next.use_count());
    if (auto s = a->next->prev.lock())
      printf("%d %ld ", s->v, s.use_count());
    std::weak_ptr<Node> w = a;
    a = nullptr;
    printf("exp%d ", w.expired());
  }
  printf("\n");
  {
    std::shared_ptr<Base> b = std::make_shared<Der>();
    printf("%d ", b->f());
    auto d = std::dynamic_pointer_cast<Der>(b);
    printf("%d %ld ", d->x, b.use_count());
    auto s = std::static_pointer_cast<Der>(b);
    s->x = 9;
    printf("%d ", b->f());
    std::shared_ptr<Base> raw(new Der);
    b = raw;
  }
  printf("\n");
  {
    std::vector<std::shared_ptr<A>> v;
    for (int i = 0; i < 3; i++)
      v.push_back(std::make_shared<A>(i));
    auto w = v;
    printf("%ld ", v[0].use_count());
    v.clear();
    printf("%ld ", w[1].use_count());
    w.erase(w.begin());
    w.pop_back();
  }
  printf("\n");
  {
    std::unique_ptr<A> u = std::make_unique<A>(7);
    std::shared_ptr<A> s = std::move(u);
    printf("%d ", s->k);
    std::shared_ptr<A> t;
    t = s;
    t.swap(s);
    printf("%d ", s == t);
    std::shared_ptr<const A> c = s;
    printf("%d ", c->k);
  }
  printf("\n");
}
