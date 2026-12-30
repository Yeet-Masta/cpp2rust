#include <algorithm>
#include <cstdio>
#include <functional>
#include <string>
#include <vector>
static int ap(const std::function<int(int)> &f, int x) { return f(x); }
int twice(int x) { return 2 * x; }
struct Add {
  int k;
  int operator()(int x) const { return x + k; }
};
struct Btn {
  std::function<void(const std::string &)> cb;
  void press() {
    if (cb)
      cb("pressed");
  }
};
int main() {
  int k = 3;
  auto add = [k](int x) { return x + k; };
  printf("%d\n", ap(add, 9));
  std::function<int(int)> fact = [&](int n) {
    return n < 2 ? 1 : n * fact(n - 1);
  };
  printf("%d\n", fact(6));
  std::vector<std::function<int(int)>> v{add, twice, Add{5},
                                         [](int x) { return -x; }};
  for (auto &f : v)
    printf("%d ", f(2));
  printf("\n");
  Btn b;
  b.press();
  int n = 0;
  b.cb = [&n](const std::string &s) {
    n += (int)s.size();
    printf("%s\n", s.c_str());
  };
  b.press();
  auto c = b;
  c.press();
  b.cb = nullptr;
  b.press();
  printf("%d %d\n", n, (int)(b.cb == nullptr));
  std::vector<int> a{3, 1, 2};
  std::sort(a.begin(), a.end(), std::greater<int>());
  printf("%d%d%d\n", a[0], a[1], a[2]);
  std::sort(a.begin(), a.end(), std::less<>());
  printf("%d%d%d %d\n", a[0], a[1], a[2], std::plus<int>()(2, 3));
  return 0;
}
