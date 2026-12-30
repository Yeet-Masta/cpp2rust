// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <memory>
#include <string>
#include <unordered_set>
#include <vector>
struct Shape {
  virtual ~Shape() = default;
  virtual int sides() const = 0;
};
struct Square : Shape {
  ~Square() override { puts("~Square"); }
  int sides() const override { return 4; }
};
struct Tree {
  int v;
  std::unique_ptr<Tree> l, r;
  std::weak_ptr<Tree> up;
  ~Tree() { printf("~T%d ", v); }
};
struct Count {
  int *n;
  template <class T> void operator()(T *p) const {
    ++*n;
    delete p;
  }
};
template <class T> struct Alloc {
  typedef T value_type;
  Alloc() {}
  template <class U> Alloc(const Alloc<U> &) {}
  T *allocate(std::size_t n) {
    printf("alloc %d\n", (int)n);
    return std::allocator<T>().allocate(n);
  }
  void deallocate(T *p, std::size_t n) {
    printf("free %d\n", (int)n);
    std::allocator<T>().deallocate(p, n);
  }
  bool operator==(const Alloc &) const { return true; }
};
struct Thrower {
  Thrower() { throw 5; }
};
std::unique_ptr<Shape> make() { return std::make_unique<Square>(); }
int main() {
  std::vector<std::unique_ptr<Shape>> shapes;
  shapes.push_back(make());
  shapes.emplace_back(new Square);
  printf("%d\n", shapes[1]->sides());
  shapes.erase(shapes.begin());
  {
    auto t = std::make_unique<Tree>();
    t->v = 1;
    t->l.reset(new Tree{2, nullptr, nullptr, {}});
    t->l->r = std::make_unique<Tree>();
    t->l->r->v = 3;
    auto moved = std::move(t->l);
    printf("%d %d\n", t->l == nullptr, moved->r->v);
  }
  printf("\n");
  int n = 0;
  {
    Count c{&n};
    std::unique_ptr<int, Count> a(new int(1), c);
    std::unique_ptr<int, Count &> b(new int(2), c);
    std::shared_ptr<int> s = std::move(a);
    std::shared_ptr<int> s2(std::move(b));
    printf("%d %d %d\n", *s, *s2, !a);
  }
  printf("%d\n", n);
  {
    auto arr = std::make_unique<std::string[]>(3);
    arr[1] = "one";
    std::unique_ptr<const int[]> ci(new int[2]{7, 8});
    printf("%s %d %d\n", arr[1].c_str(), (int)arr[0].size(), ci[1]);
    arr.reset();
    printf("%d\n", arr.get() == nullptr);
  }
  {
    auto s = std::allocate_shared<std::string>(Alloc<std::string>(), 3, 'x');
    std::weak_ptr<std::string> w = s;
    printf("%s %ld\n", s->c_str(), w.use_count());
  }
  {
    auto a = std::make_shared<int[]>(4, 9);
    auto b = std::make_shared<int[3]>();
    printf("%d %d\n", a[3], b[2]);
  }
  try {
    std::make_shared<Thrower>();
  } catch (int e) {
    printf("caught %d\n", e);
  }
  try {
    std::weak_ptr<int> w;
    std::shared_ptr<int> s(w);
  } catch (const std::bad_weak_ptr &e) {
    printf("%s\n", e.what());
  }
  std::map<std::shared_ptr<int>, int, std::owner_less<std::shared_ptr<int>>> m;
  auto k = std::make_shared<int>(3);
  m[k] = 4;
  std::shared_ptr<int> other(k, nullptr);
  printf("%d %d\n", m[other], (int)m.size());
  std::unordered_set<std::shared_ptr<int>> set{k, k, nullptr};
  printf("%d %ld\n", (int)set.size(), k.use_count());
  std::shared_ptr<int> d(new int(1), Count{&n});
  printf("%d %d\n", std::get_deleter<Count>(d)->n == &n,
         std::get_deleter<int>(d) == nullptr);
  d.reset();
  printf("%d\n", n);
  auto x = std::make_shared<int>(1), y = std::make_shared<int>(2);
  swap(x, y);
  printf("%d %d %d %d\n", *x, *y, x < y || y < x, (x <=> x) == 0);
  auto z = std::atomic_load(&x);
  printf("%ld\n", z.use_count());
  std::unique_ptr<int> p = nullptr;
  p = std::make_unique<int>(3);
  int *raw = p.release();
  printf("%d %d\n", *raw, (bool)p);
  delete raw;
  if (!p)
    p.reset(new int);
  *p = 6;
  std::unique_ptr<int> q;
  q.swap(p);
  printf("%d %d\n", *q, p != q);
}
