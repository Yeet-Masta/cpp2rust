#include <cstdio>
#include <map>
#include <memory>
#include <string>
#include <vector>
struct Vec {
  float x, y;
  Vec(float a, float b) : x(a), y(b) {}
  Vec operator+(const Vec &o) const { return Vec(x + o.x, y + o.y); }
};
struct Box {
  Vec lo, hi;
  int n = 3;
};
struct Option {
  std::string name;
  int v;
};
class String {
  std::string s;

public:
  String(const char *c) : s(c) {}
  const char *c() const { return s.c_str(); }
};
struct Ptr {
  int *p;
};
struct Value {
  int v;
  virtual int get() { return v; }
  virtual ~Value() {}
};
struct Rc : Value {
  int get() override { return 9; }
};
struct Iterator {
  int i;
  bool next() { return i++ < 3; }
};
struct Constructor {
  int k;
};
struct Result {
  int ok;
};
struct Some {
  int s;
};
enum Default { None, Ok, Err };
struct Write {
  int w;
};
struct Clone {
  Clone() {}
  Clone(const Clone &) { printf("cc "); }
};
struct Drop {
  ~Drop() { printf("~Drop "); }
};
template <class T> struct UniquePtr {
  T *t;
  UniquePtr(T *t) : t(t) {}
  ~UniquePtr() { delete t; }
};
int main() {
  std::vector<Vec> v;
  v.push_back(Vec(1, 2) + Vec(3, 4));
  Box b{Vec(0, 0), Vec(1, 1)};
  Option o{"n", 4};
  String s("str");
  int k = 5;
  Ptr p{&k};
  *p.p = 6;
  std::unique_ptr<Value> r = std::make_unique<Rc>();
  Iterator it{0};
  int c = 0;
  while (it.next())
    c++;
  Constructor q{1};
  Result res{2};
  Some so{3};
  Default d = Err;
  Write w{4};
  Clone c1;
  Clone c2 = c1;
  Drop dd;
  UniquePtr<int> u(new int(8));
  std::map<std::string, Option> m;
  m["a"] = o;
  printf("%zu %g %d %s%d %s %d %d %d %d %d %d %d %d %d %d\n", v.size(), v[0].y,
         b.n, m["a"].name.c_str(), o.v, s.c(), k, r->get(), c, q.k, res.ok,
         so.s, d, w.w, *u.t, None);
}
