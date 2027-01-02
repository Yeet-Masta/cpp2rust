// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Member pointers, mixins, policies and bit-fields.

#include <cstddef>
#include <cstdio>
#include <functional>
#include <string>
#include <tuple>
#include <type_traits>
#include <utility>
#include <vector>

template <class C, class T> struct Field {
  const char *name;
  T C::*ptr;
};
template <class C, class... T> struct Meta {
  std::tuple<Field<C, T>...> f;
  template <class F> void each(C &c, F fn) const {
    std::apply([&](auto &...x) { (fn(x.name, c.*(x.ptr)), ...); }, f);
  }
};
struct Person {
  std::string name;
  int age;
  double h;
  static constexpr auto meta() {
    return Meta<Person, std::string, int, double>{
        {Field<Person, std::string>{"name", &Person::name},
         Field<Person, int>{"age", &Person::age},
         Field<Person, double>{"h", &Person::h}}};
  }
};
struct Show {
  void operator()(const char *n, std::string &s) const {
    printf("%s=%s ", n, s.c_str());
  }
  void operator()(const char *n, int &i) const { printf("%s=%d ", n, i++); }
  template <class T>
  std::enable_if_t<std::is_floating_point_v<T>> operator()(const char *n,
                                                           T &d) const {
    printf("%s=%.1f ", n, d);
    d *= 2;
  }
};
template <class D> struct Chain {
  D &add(int x) {
    self().total += x;
    return self();
  }
  template <class F> D &when(bool c, F f) {
    if (c)
      f(self());
    return self();
  }

private:
  D &self() { return static_cast<D &>(*this); }
};
struct Sum : Chain<Sum> {
  int total = 0;
};
template <class... M> struct Mixed : M... {
  Mixed(M... m) : M(std::move(m))... {}
  int sum() const { return (M::value() + ...); }
};
struct A1 {
  int a;
  int value() const { return a; }
};
struct B1 {
  int b;
  int value() const { return b * 10; }
};
struct Loud {
  static void log(const char *s) { printf("<%s>", s); }
};
struct Quiet {
  static void log(const char *) {}
};
template <class Log, template <class...> class Cont = std::vector>
class Stack : private Log {
  Cont<int> c_;

public:
  using Log::log;
  void push(int x) {
    log("push");
    c_.push_back(x);
  }
  int pop() {
    int x = c_.back();
    c_.pop_back();
    return x;
  }
  explicit operator bool() const { return !c_.empty(); }
};
class Gate {
  int (Gate::*state_)(int) = &Gate::closed;
  int n_ = 0;
  int closed(int k) {
    if (k == 1)
      state_ = &Gate::open;
    return 0;
  }
  int open(int k) {
    ++n_;
    if (k == 2)
      state_ = &Gate::closed;
    return n_;
  }

public:
  int feed(int k) { return (this->*state_)(k); }
};
template <int N> struct Fib {
  static constexpr int value = Fib<N - 1>::value + Fib<N - 2>::value;
};
template <> struct Fib<0> {
  static constexpr int value = 0;
};
template <> struct Fib<1> {
  static constexpr int value = 1;
};
struct Bits {
  unsigned a : 3, b : 5;
  signed c : 4;
  bool d : 1;
  unsigned : 0;
  unsigned e : 7;
};
union Num {
  float f;
  unsigned u;
  struct {
    unsigned char lo, hi;
  } b;
};
int &pick(int (&arr)[4], std::ptrdiff_t i) { return arr[i]; }
int (*table[3])(int) = {[](int x) { return x + 1; },
                        [](int x) { return x * 2; }, +[](int x) { return -x; }};
void fill(int (*grid)[3], int rows) {
  for (int i = 0; i < rows; ++i)
    for (int &x : grid[i])
      x = i * 3 + int(&x - grid[i]);
}
int main() {
  Person p{"Ann", 30, 1.5};
  Person::meta().each(p, Show{});
  Person::meta().each(p, Show{});
  printf("\n");
  Sum s;
  printf("%d ", s.add(1)
                    .add(2)
                    .when(true, [](Sum &x) { x.add(10); })
                    .when(false, [](Sum &x) { x.add(100); })
                    .total);
  printf("%d\n", Mixed<A1, B1>({1}, {2}).sum());
  Stack<Loud> l;
  l.push(3);
  Stack<Quiet> q;
  q.push(4);
  printf("%d%d%d\n", l.pop(), q.pop(), bool(q));
  Gate g;
  for (int k : {0, 1, 5, 2, 5})
    printf("%d", g.feed(k));
  printf(" %d\n", Fib<12>::value);
  Bits b{};
  b.a = 9;
  b.b = 31;
  b.c = -3;
  b.d = 2;
  b.e = 200;
  b.b++;
  printf("%u %u %d %d %u %zu\n", b.a, b.b, b.c, b.d, b.e, sizeof b);
  Num n;
  n.f = 1.0f;
  printf("%x ", n.u);
  n.u = 0x1234;
  printf("%x %x\n", n.b.lo, n.b.hi);
  int arr[4] = {1, 2, 3, 4};
  pick(arr, 2) += 5;
  int *e = std::end(arr);
  printf("%d %td %d %d %d\n", arr[2], e - arr, table[0](1), table[1](4),
         table[2](5));
  int grid[2][3];
  fill(grid, 2);
  printf("%d %d %d\n", grid[1][2], (*(grid + 1))[1], *(*grid + 2));
  [&, x = 3]() mutable {
    x += arr[0];
    printf("%d ", x);
  }();
  auto rec = [](auto &&self, int k) -> int {
    return k ? k + self(self, k - 1) : 0;
  };
  printf("%d ", rec(rec, 10));
  std::function<int(Person &)> mf = std::mem_fn(&Person::age);
  printf("%d ", mf(p));
  int i = 5;
  i += 7;
  switch (int z = i & 1; z) {
  case 0:
    printf("even ");
    [[fallthrough]];
  default:
    printf("d\n");
  }
}
