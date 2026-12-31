// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static local variables whose initializers use the objects of the function.

#include <atomic>
#include <cstdio>
#include <memory>
#include <string>
#include <thread>
#include <vector>
struct P {
  int v;
  P(int v) : v(v) { printf("P%d ", v); }
  virtual ~P() { printf("~P%d ", v); }
  virtual int get() { return v; }
};
struct Reg {
  int id;
  Reg(int id) : id(id) {}
  int &slot(int seed) {
    static int s = seed * 10 + this->id;
    return s;
  }
  P &poly() {
    static P p(id);
    return p;
  }
};
template <class T> const std::vector<T> &table(T a, int n) {
  static const std::vector<T> t(n, a);
  return t;
}
int &ref(int &x) {
  static int &r = x;
  return r;
}
int tl(int seed) {
  thread_local int v = seed;
  return v++;
}
int in_lambda(int x) {
  auto f = [&](int y) {
    static int z = x + y;
    return z++;
  };
  f(1);
  return f(100);
}
int cnt() {
  static std::unique_ptr<int> p = std::make_unique<int>(7);
  return ++*p;
}
const char *arr(int i) {
  static const std::string names[] = {"zero", "one", std::to_string(i)};
  return names[2].c_str();
}
int agg(int i) {
  static struct {
    int a, b[2];
  } s = {i, {i + 1, i + 2}};
  return s.a * 100 + s.b[0] * 10 + s.b[1];
}
int rec(int n) {
  if (n == 0) {
    static int base = n + 5;
    return base;
  }
  return rec(n - 1);
}
int main() {
  Reg a(1), b(2);
  printf("%d ", a.slot(3));
  b.slot(9)++;
  printf("%d %d %d ", a.slot(0), a.poly().get(), b.poly().get());
  printf("%zu %zu %s ", table(1, 3).size(), table(2, 9).size(),
         table<std::string>("q", 1)[0].c_str());
  int x = 1, y = 2;
  ref(x) = 5;
  ref(y) = 6;
  printf("%d %d ", x, y);
  tl(3);
  tl(9);
  int other = 0;
  std::thread([&] { other = tl(50); }).join();
  printf("%d %d ", tl(0), other);
  printf("%d %d %d %s %s %d %d %d\n", in_lambda(5), in_lambda(9), cnt() + cnt(),
         arr(4), arr(5), agg(1), agg(7), rec(3));
  std::atomic<int> made{0};
  std::vector<std::thread> ts;
  int sum = 0;
  static std::atomic<int> total{0};
  for (int i = 0; i < 4; ++i)
    ts.emplace_back([&made] {
      static int once = [&] {
        std::this_thread::yield();
        return ++made;
      }();
      total += once;
    });
  for (auto &t : ts)
    t.join();
  printf("%d %d\n", made.load(), total.load());
}
