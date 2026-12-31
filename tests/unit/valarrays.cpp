// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <numeric>
#include <valarray>
template <class T> static void show(const char *n, const std::valarray<T> &v) {
  std::cout << n;
  for (auto x : v)
    std::cout << ' ' << x;
  std::cout << '\n';
}
static double cube(double x) { return x * x * x; }
class Matrix {
public:
  Matrix(size_t r, size_t c) : r_(r), c_(c), d_(r * c) {
    std::iota(std::begin(d_), std::end(d_), 1.0);
  }
  std::slice_array<double> row(size_t i) {
    return d_[std::slice(i * c_, c_, 1)];
  }
  std::valarray<double> column(size_t i) const {
    return d_[std::slice(i, r_, c_)];
  }
  std::valarray<double> times(const std::valarray<double> &v) const {
    std::valarray<double> out(r_);
    for (size_t i = 0; i < r_; ++i)
      out[i] = (std::valarray<double>(d_[std::slice(i * c_, c_, 1)]) * v).sum();
    return out;
  }
  const std::valarray<double> &data() const { return d_; }

private:
  size_t r_, c_;
  std::valarray<double> d_;
};
int main() {
  Matrix m(3, 4);
  show("col", m.column(2));
  m.row(1) = 0.5;
  m.row(2) *= std::valarray<double>{1, 2, 3, 4};
  m.row(0) = m.row(2);
  show("m", m.data());
  show("mv", m.times({1, 0, 0, 1}));
  std::valarray<int> v{5, 3, 8, 1, 9, 2};
  show("shift", v.shift(2));
  show("shift", v.shift(-2));
  show("cshift", v.cshift(-1));
  show("cshift", v.cshift(8));
  v[v > 4] = -1;
  show("mask", v);
  std::valarray<size_t> idx{0, 3, 5};
  v[idx] += std::valarray<int>{10, 20, 30};
  show("ind", v);
  const std::valarray<int> c = v;
  show("cind", std::valarray<int>(c[idx]));
  show("ops", std::valarray<int>((c << 1) % 7 + 3 - c));
  show("neg", std::valarray<int>(-c));
  show("not", std::valarray<bool>(!(c == v)));
  int raw[24];
  for (int i = 0; i < 24; ++i)
    raw[i] = i;
  std::valarray<int> g(raw, 24);
  std::gslice gs(3, {2, 3}, {12, 4});
  show("gslice", std::valarray<int>(g[gs]));
  g[gs] = 0;
  std::cout << g.sum() << ' ' << g.min() << ' ' << g.max() << '\n';
  std::valarray<double> x{0.25, 1, 4};
  show("f", std::valarray<double>(std::pow(x, 2.0) + std::sqrt(x)));
  show("cube", std::valarray<double>(x.apply(cube)));
  show("abs", std::valarray<double>(std::abs(1.0 - x)));
  x.resize(2, 7);
  show("resize", x);
  std::valarray<double> y = std::move(x);
  std::cout << x.size() << y.size() << '\n';
  swap(x, y);
  std::cout << x.size() << y.size() << '\n';
  y = x;
  y /= 2;
  show("y", y);
  std::cout << (x == y).max() << (x != y).min() << '\n';
}
