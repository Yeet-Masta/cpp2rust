// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <memory>
#include <vector>
struct Node : std::enable_shared_from_this<Node> {
  int v;
  explicit Node(int v) : v(v) {}
  ~Node() { printf("~%d\n", v); }
  std::shared_ptr<Node> self() { return shared_from_this(); }
};
struct Base {
  virtual ~Base() { printf("~Base\n"); }
  virtual int f() const { return 1; }
};
struct Der : Base {
  int x = 9;
  int f() const override { return x; }
  ~Der() { printf("~Der\n"); }
};
void del(int *p) {
  printf("del %d\n", *p);
  delete p;
}
struct Closer {
  void operator()(FILE *f) const {
    printf("close\n");
    fclose(f);
  }
};
int main() {
  auto n = std::make_shared<Node>(1);
  auto m = n->self();
  printf("%ld %d\n", n.use_count(), m == n);
  {
    std::shared_ptr<int> p(new int(5), [](int *q) {
      printf("lambda %d\n", *q);
      delete q;
    });
    auto q = p;
    printf("%d\n", *q);
  }
  {
    std::shared_ptr<int> p(new int(6), del);
    p.reset(new int(7), del);
    printf("%d\n", *p);
  }
  {
    std::unique_ptr<int, void (*)(int *)> u(new int(8), del);
    *u += 1;
  }
  {
    std::unique_ptr<FILE, Closer> f(fopen("/dev/null", "r"));
    printf("%d\n", f != nullptr);
  }
  {
    std::unique_ptr<FILE, int (*)(FILE *)> f(fopen("/dev/null", "r"), &fclose);
    printf("%d\n", (bool)f);
  }
  std::shared_ptr<Base> b = std::make_shared<Der>();
  auto d = std::dynamic_pointer_cast<Der>(b);
  auto s = std::static_pointer_cast<Der>(b);
  std::shared_ptr<const Base> cb = b;
  auto nc = std::const_pointer_cast<Base>(cb);
  printf("%d %d %d %ld\n", d->x, s->f(), nc->f(), b.use_count());
  std::shared_ptr<int> alias(d, &d->x);
  *alias = 4;
  printf("%d %ld\n", b->f(), alias.use_count());
  std::weak_ptr<Node> w = n;
  n.reset();
  m.reset();
  printf("%d %d\n", w.expired(), w.lock() == nullptr);
  std::shared_ptr<int[]> arr(new int[3]{1, 2, 3});
  printf("%d\n", arr[2]);
  std::shared_ptr<void> v = std::make_shared<Der>();
  v.reset();
  printf("end\n");
}
