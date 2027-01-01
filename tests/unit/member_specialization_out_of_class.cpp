// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Explicit specializations of member templates.

#include <cstdio>
namespace {
struct Indexer {
  int total = 0;
  template <int N> void step(const int *p);
  template <int N> static Indexer run(const int *p) {
    Indexer i;
    i.step<N>(p);
    return i;
  }
  void add(int i) { total += i; }
  template <typename T> T get() const;
};
template <> void Indexer::step<2>(const int *p) {
  add(p[0]);
  add(p[1]);
}
template <> void Indexer::step<1>(const int *p) { add(p[0] * 100); }
template <> double Indexer::get<double>() const { return total / 2.0; }
template <typename T> T Indexer::get() const { return total; }
} // namespace
struct Inside {
  template <int N> int f() { return N; }
  template <> int f<1>() { return 100; }
};
int main() {
  int a[] = {3, 4};
  std::printf("%d %d %g %d\n", Indexer::run<2>(a).total,
              Indexer::run<1>(a).total, Indexer::run<2>(a).get<double>(),
              Indexer::run<1>(a).get<int>());
  Inside i;
  std::printf("%d %d\n", i.f<1>(), i.f<2>());
}
