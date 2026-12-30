#include <cassert>
#include <functional>
struct H {
  int a, b;
  int get(int x) { return a + x; }
};
struct F {
  int operator()(int x) const { return x * 2; }
};
static int twice(int x) { return 2 * x; }
int main() {
  H h{1, 2};
  std::reference_wrapper<H> r(h);
  assert(std::invoke(&H::b, r) == 2);
  assert(std::invoke(&H::get, r, 3) == 4);
  H *p = &h;
  assert(std::invoke(&H::get, p, 3) == 4);
  assert(std::invoke(twice, 4) == 8);
  assert(std::invoke(F(), 4) == 8);
  assert(std::invoke(&twice, 4) == 8);
  assert(std::invoke(&H::a, p) == 1);
  std::invoke(&H::a, h) = 7;
  assert(h.a == 7);
  assert(std::invoke([](int a) { return a; }, 3) == 3);
}
