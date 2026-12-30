#include <cstdio>
#include <memory>
#include <string>
#include <vector>
struct A {
  virtual ~A() { printf("~A "); }
  virtual std::string who() const = 0;
  int k = 1;
};
struct B : A {
  std::string s;
  B(std::string s) : s(s) {}
  ~B() { printf("~B(%s) ", s.c_str()); }
  std::string who() const override { return "B" + s; }
};
struct C : A {
  int n;
  C(int n) : n(n) {}
  std::string who() const override { return "C" + std::to_string(n); }
};
std::unique_ptr<A> make(int i) {
  if (i % 2)
    return std::make_unique<B>(std::to_string(i));
  return std::make_unique<C>(i);
}
void use(const A &a) { printf("%s ", a.who().c_str()); }
void take(std::unique_ptr<A> a) { printf("t:%s ", a->who().c_str()); }
int main() {
  std::vector<std::unique_ptr<A>> v;
  for (int i = 0; i < 4; i++)
    v.push_back(make(i));
  for (auto &p : v) {
    use(*p);
    p->k++;
  }
  printf("%d\n", v[0]->k);
  std::unique_ptr<A> p(new B("x"));
  p = std::make_unique<C>(7);
  use(*p);
  p.reset(new B("y"));
  use(*p);
  take(std::move(p));
  printf("%d\n", p == nullptr);
  std::unique_ptr<B> b = std::make_unique<B>("z");
  A *raw = b.get();
  use(*raw);
  std::unique_ptr<A> up = std::move(b);
  use(*up);
  A *rel = up.release();
  delete rel;
  printf("\n");
  v.clear();
  printf("\n");
}
