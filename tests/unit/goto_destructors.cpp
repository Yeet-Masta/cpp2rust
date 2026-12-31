// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <memory>
#include <string>
struct T {
  int id;
  T(int i) : id(i) { std::cout << "+" << id << ' '; }
  ~T() {
    std::cout << "-" << id << ' ';
    id = -1;
  }
  explicit operator bool() const { return id > 0; }
};
struct M {
  T t{9};
  ~M() {
    int i = 0;
    T l(8);
  again:
    if (i++ < 2) {
      T k(7);
      goto again;
    }
    std::cout << "m ";
  }
};
void loops(int n) {
  for (T a(1); a.id < n; a.id++) {
    T b(2);

    for (int i = 0; i < 4; i++) {
      T c(3);
      T d(4);
      if (i == 0)
        continue;
      if (a.id == 1)
        break;
    inner:
      std::cout << "in ";
      if (a.id == 3)
        goto out;
      if (i > 5)
        break;
    }
    std::cout << "| ";
  }
out:
  std::cout << "out\n";
}
int sw(int n) {
  auto p = std::make_unique<T>(5);
  switch (n) {
  case 0: {
    T a(6);
    if (p->id)
      goto two;
    std::cout << "no";
  } break;
  two:
  case 2:
    std::cout << "two ";
    break;
  default: {
    T z(10);
    break;
  }
  }
  if (T e{11}; n == 1) {
    T f(12);
    if (p)
      goto end;
  } else {
  end:
    std::cout << "end ";
  }
  return p->id;
}
void thrower(int n) {
  T a(1);
  int i = 0;
again:
  T b(2);
  if (i++ < n)
    goto again;
  throw i;
}
int trying(int n) {
  T a(1);
again:
  T b(2);
  try {
    T c(3);
    if (n-- > 0)
      goto again;
    if (n == -1)
      return 5;
  } catch (...) {
  }
  return 0;
}
int main() {
  loops(1);
  loops(4);
  for (int i = 0; i < 4; i++)
    std::cout << sw(i) << '\n';
  {
    M m;
  }
  std::cout << '\n';
  try {
    thrower(2);
  } catch (int i) {
    std::cout << i << '\n';
  }
  std::cout << trying(2) << '\n';
  auto l = [](int k) {
    T q(1);
  re:
    T w(2);
    if (k--)
      goto re;
    return k;
  };
  std::cout << l(2) << '\n';
}
