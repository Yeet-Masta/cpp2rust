// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to volatile member functions.
#include <functional>
#include <iostream>
struct X {
  int n = 2;
  int func(int i) { return i + n; }
  int func_v(int s) volatile { return s + n; }
  int func_cv(int d) const volatile { return d + n; }
};
template <class C, class R, class... A>
R call(C &c, R (C::*f)(A...) volatile, A... a) {
  return (c.*f)(a...);
}
int main() {
  X x;
  volatile X vx;
  std::cout << std::mem_fn(&X::func)(x, 1) << std::mem_fn(&X::func_v)(x, 2)
            << std::mem_fn(&X::func_cv)(vx, 3) << std::mem_fn(&X::func_v)(vx, 4)
            << '\n';
  std::function<int(X &, int)> f = &X::func_v;
  std::cout << f(x, 5) << call(x, &X::func_v, 7) << vx.func_v(8) << '\n';
}
