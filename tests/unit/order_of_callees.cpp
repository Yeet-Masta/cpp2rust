// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The pointer that a call goes through is evaluated before the arguments.

#include <cstdio>
#include <functional>
int f(int i) {
  printf("f%d ", i);
  return i;
}
int add(int a, int b) { return a + b; }
int addr(const int &a, int &&b) { return a - b; }
typedef int (*Fp)(int, int);
Fp get(int i) {
  f(i);
  return add;
}
int (*getr(int i))(const int &, int &&) {
  f(i);
  return addr;
}
struct Fn {
  Fn(int i) { f(i); }
  int operator()(int a, int b) { return a * b; }
};
Fp table[2] = {add, add};
int main() {
  printf("%d\n", get(1)(f(2), f(3)));
  printf("%d\n", getr(1)(f(2), f(3)));
  printf("%d\n", Fn(1)(f(2), f(3)));
  int i = 0;
  printf("%d\n", table[i++](i, i++));
  printf("%d\n", (*get(4))(f(5), f(6)));
  auto l = [&](int x) {
    f(x);
    return [x](int y) { return x + y; };
  };
  printf("%d\n", l(7)(f(8)));
  std::function<int(int)> g = [](int x) { return x; };
  auto gg = [&](int x) -> std::function<int(int)> & {
    f(x);
    return g;
  };
  printf("%d\n", gg(9)(f(10)));
}
