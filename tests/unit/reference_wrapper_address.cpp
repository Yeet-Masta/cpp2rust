// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Addresses of std::reference_wrapper objects.
#include <functional>
#include <iostream>
#include <memory>
#include <new>
struct X {
  int n;
};
template <class T, class... A> void construct(T &object, A &&...args) {
  ::new (static_cast<void *>(std::addressof(object)))
      T(std::forward<A>(args)...);
}
template <class T> void show(T &o) {
  T *p = std::addressof(o), *q = &o;
  std::cout << (p == q) << '\n';
}
int main() {
  X x{4}, y{5};
  std::reference_wrapper<X> w(x);
  show(w);
  construct(w, y);
  std::cout << w.get().n << '\n';
  X *px = &x;
  show(px);
  construct(px, &y);
  std::cout << px->n << '\n';
  std::reference_wrapper<X> *pw = std::addressof(w);
  std::cout << pw->get().n << (*pw).get().n << '\n';
}
