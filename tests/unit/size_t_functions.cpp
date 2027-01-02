// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions whose parameters have the type std::size_t as arguments.
#include <algorithm>
#include <cstdio>
#include <functional>
#include <future>
#include <thread>
#include <vector>
void worker(size_t i) {
  if (i == 7)
    puts("seven");
}
size_t twice(size_t i) { return 2 * i; }
void wait_for(std::future<void> &f) { f.wait(); }
int cmp(const void *a, const void *b) {
  return *(const size_t *)a < *(const size_t *)b;
}
template <class F> size_t apply(F f, size_t x) { return f(x); }
template <class F> size_t fwd(F &&f, size_t x) { return std::forward<F>(f)(x); }
template <class R, class A> R deduced(R (*f)(A), A a) { return f(a); }
int main() {
  unsigned long (*p)(unsigned long) = twice;
  size_t (*q)(size_t) = p;
  q = twice;
  p = q;
  printf("%zu %zu\n", q(3), p(4));
  printf("%zu %zu %zu\n", apply(twice, 5), fwd(twice, 6),
         deduced(twice, size_t(7)));
  std::function<unsigned long(unsigned long)> fn = twice;
  printf("%lu\n", fn(8));
  std::thread t(worker, size_t(7));
  t.join();
  std::vector<std::thread> ts;
  ts.push_back(std::thread(worker, 7ul));
  ts.back().join();
  std::promise<void> pr;
  std::future<void> f = pr.get_future();
  std::thread w(wait_for, std::ref(f));
  pr.set_value();
  w.join();
  auto b = std::bind(twice, std::placeholders::_1);
  printf("%zu\n", b(9));
  std::vector<size_t> v{1, 2, 3};
  std::transform(v.begin(), v.end(), v.begin(), twice);
  printf("%zu\n", v[2]);
  printf("%zu\n", std::async(twice, 11).get());
}
