#include <cassert>
#include <functional>
struct H {
  int a, b;
};
int main() {
  H h{1, 2};
  std::reference_wrapper<H> r(h);
  H &x = r;
  x.a = 5;
  assert(h.a == 5);
  static_cast<H &>(r).b = 9;
  assert(h.b == 9);
  int H::*m = &H::a;
  assert(static_cast<H &>(r).*m == 5);
  assert(((H &)r).b == 9);
}
