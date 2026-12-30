#include <cstdio>
#include <optional>
#include <string>
#include <vector>
struct T {
  int v;
  T(int v) : v(v) { printf("c%d ", v); }
  T(const T &o) : v(o.v) { printf("cc%d ", v); }
  T(T &&o) : v(o.v) {
    o.v = 0;
    printf("m%d ", v);
  }
  T &operator=(const T &o) {
    v = o.v;
    printf("a%d ", v);
    return *this;
  }
  ~T() { printf("d%d ", v); }
};
std::optional<int> f(int x) {
  if (x > 0)
    return x * 2;
  return std::nullopt;
}
std::optional<std::string> g(bool b) {
  if (!b)
    return {};
  return "hello";
}
int main() {
  auto a = f(3), b = f(-1);
  printf("%d %d %d\n", a.has_value(), *a, b.value_or(-7));
  if (auto s = g(true))
    printf("%s %zu\n", s->c_str(), s->size());
  printf("%s\n", g(false).value_or("none").c_str());
  {
    std::optional<T> o;
    o = T(4);
    std::optional<T> p = o;
    o.reset();
    p->v = 9;
    printf("%d %d\n", (int)o.has_value(), p.value().v);
    o.emplace(7);
  }
  printf("\n");
  std::vector<std::optional<int>> v{1, std::nullopt, 3};
  int n = 0;
  for (auto &x : v)
    if (x)
      n += *x;
  printf("%d %d %d\n", n, (int)(a == 6), (int)(b == std::nullopt));
  a = std::nullopt;
  printf("%d\n", (int)(a == b));
  return 0;
}
