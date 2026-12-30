#include <cstdio>
#include <string>
template <class A, class B> struct Two : A, B {
  Two(A a, B b) : A(a), B(b) {}
  using A::operator();
  using B::operator();
};
template <class... Ts> struct Over : Ts... {
  using Ts::operator()...;
};
template <class... Ts> Over(Ts...) -> Over<Ts...>;
struct Plain {
  int operator()(char c) const { return c + 1; }
};
template <class F, class T> auto call(const F &f, T x) { return f(x); }
int main() {
  int base = 10;
  std::string pre = "p:";
  auto a = [](int i) { return i * 2; };
  auto b = [base](double d) { return d + base; };
  Two<decltype(a), decltype(b)> two(a, b);
  printf("%d %g\n", two(4), two(1.5));
  Over o{[&](int i) {
           base += i;
           return base;
         },
         [pre](const std::string &s) { return pre + s; }, Plain{}};
  printf("%d %s %d\n", o(5), o(std::string("x")).c_str(), o('a'));
  printf("%d %d\n", base, call(o, 1));
  auto copy = o;
  printf("%d %s\n", copy(2), copy(std::string("y")).c_str());
  Over g{[](auto x) { return sizeof(x); }, [](const char *s) { return s[0]; }};
  printf("%d %c\n", (int)g(1.0), g("hey"));
  int n = 0;
  Over m{[n](int) mutable { return ++n; }, [](double) { return 0; }};
  m(1);
  m(1);
  printf("%d %d\n", m(1), n);
  const Over<decltype(a)> &ref = Over<decltype(a)>{a};
  printf("%d\n", ref(21));
  const decltype(a) &as_base = ref;
  printf("%d\n", as_base(3));
}
