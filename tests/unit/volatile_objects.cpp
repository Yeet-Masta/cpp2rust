// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <type_traits>
struct D {
  volatile int a;
  int b;
  int get() const volatile { return b; }
  void set(int x) volatile { b = x; }
  volatile int bits : 5;
};
template <class T> T load(const volatile T &x) { return x; }
template <class T> void store(volatile T &x, T v) { x = v; }
enum class E { A, B };
int main() {
  volatile int v = 1, w;
  int a = (v = 4) + 1;
  (w = 5) = 6;
  ++(v += 2);
  int b = w = v;
  volatile int &r = v;
  r *= 3;
  std::printf("%d %d %d %d\n", a, b, v, w);
  D d{1, 2, 3};
  volatile D &q = d;
  q.set(9);
  q.a++;
  q.bits = 7;
  q.bits += 2;
  std::printf("%d %d %d %d\n", q.get(), q.a, d.bits, load(d.a));
  volatile double x;
  store(x, 2.5);
  x = x + 1;
  volatile E e = E::A;
  e = E::B;
  const volatile long k = 5;
  volatile char arr[3] = {'a', 'b', 0};
  arr[1]++;
  for (volatile int i = 0; i < 3; i = i + 1)
    std::printf("%d", arr[i]);
  int n = 3;
  volatile int *volatile p = &n;
  *p = *p + 1;
  p = &v;
  bool same = p == &v;
  std::printf(" %g %d %ld %d %d %d\n", (double)x, e == E::B, k, n, *p, same);
  volatile bool t = false;
  if (!t)
    t = true;
  while (t) {
    t = false;
  }
  auto l = [&] { return v; };
  int c = l() ? v : w;
  std::printf("%d %d\n", t ? 1 : 0, c);
}
