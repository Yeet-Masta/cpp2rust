#include <cstdio>
#include <string>
struct C {
  int v = 1;
  int bump() { return ++v; }
};
int inc(int &r) { return ++r; }
int sum(int a, int b) { return a + b; }
int twice(int *p) {
  *p *= 2;
  return *p;
}
int main() {
  int x = 1;
  int a = sum(x, inc(x));
  printf("%d\n", a);
  printf("%d %d\n", x, inc(x));
  C c;
  printf("%d %d\n", c.v, c.bump());
  int s = sum(c.v, c.bump());
  printf("%d\n", s);
  int arr[2] = {1, 2};
  printf("%d %d\n", arr[0], twice(&arr[0]));
  auto f = [&] { return ++x; };
  printf("%d %d\n", x, f());
  std::string t = "ab";
  printf("%zu %zu\n", t.size(), t.append("c").size());
}
