#include <algorithm>
#include <cstdio>
#include <functional>
#include <map>
#include <memory>
#include <string>
#include <vector>
struct P {
  std::string name;
  int age;
  P(std::string n, int a) : name(n), age(a) {}
  const std::string &get() const { return name; }
  bool older(const P &o) const { return age > o.age; }
  void grow(int n = 1) { age += n; }
  P &self() { return *this; }
  int refq() & { return 1; }
  int refq() && { return 2; }
  static int st(int x) { return x; }
  template <class T> T as(T x) const { return x + age; }
  int operator+(int x) { return age + x; }
};
class Machine {
  int state_ = 0;
  typedef void (Machine::*State)(char);
  State current_;
  std::string log_;
  void idle(char c) {
    if (c == 's') {
      current_ = &Machine::running;
      log_ += "start ";
    }
  }
  void running(char c) {
    ++state_;
    if (c == 'e') {
      current_ = &Machine::idle;
      log_ += "end ";
    }
  }

public:
  Machine() : current_(&Machine::idle) {}
  void feed(const char *s) {
    while (*s)
      (this->*current_)(*s++);
    printf("%d %s\n", state_, log_.c_str());
  }
};
struct Conv {
  operator int() const { return 5; }
};
int main() {
  P p("ann", 30), q("bob", 25);
  const std::string &(P::*g)() const = &P::get;
  printf("%s %s\n", (p.*g)().c_str(), (q.*g)().c_str());
  void (P::*grow)(int) = &P::grow;
  (p.*grow)(4);
  P *ptr = &q;
  (ptr->*grow)(2);
  printf("%d %d\n", p.age, q.age);
  printf("%d\n", std::mem_fn(&P::older)(p, q));
  P &(P::*s)() = &P::self;
  (p.*s)().age = 1;
  printf("%d\n", p.age);
  int (P::*l)() & = &P::refq;
  int (P::*r)() && = &P::refq;
  printf("%d %d\n", (p.*l)(), (P("x", 1).*r)());
  double (P::*as)(double) const = &P::as<double>;
  printf("%.1f\n", (p.*as)(1.5));
  int (P::*plus)(int) = &P::operator+;
  printf("%d\n", (p.*plus)(3));
  Machine().feed("xsabes1");
  std::map<std::string, void (P::*)(int)> ops{{"grow", &P::grow}};
  (p.*ops["grow"])(10);
  printf("%d\n", p.age);
  std::vector<P> v{p, q};
  std::vector<std::string> names;
  std::transform(v.begin(), v.end(), std::back_inserter(names),
                 std::mem_fn(&P::name));
  printf("%s %s\n", names[0].c_str(), names[1].c_str());
  auto u = std::make_unique<P>("uni", 3);
  printf("%s\n", ((*u).*g)().c_str());
  auto bound = std::bind(&P::get, std::placeholders::_1);
  printf("%s\n", bound(q).c_str());
  std::function<void(P *, int)> fn = &P::grow;
  fn(&q, 3);
  printf("%d\n", q.age);
  void (P::*none)(int) = nullptr;
  std::function<void(P &, int)> empty = none;
  printf("%d %d\n", !none, !empty);
  bool same = grow == &P::grow;
  printf("%d\n", same);
}
