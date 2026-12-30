// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <complex>
#include <cstdio>
#include <iostream>
int main() {
  std::complex<double> a(1, 2), b(3, -1), c = a * b + 2.0;
  printf("%g %g\n", c.real(), c.imag());
  c /= b;
  c -= a;
  printf("%g %g\n", c.real(), c.imag());
  printf("%g %g %g\n", std::abs(a), std::arg(a), std::norm(a));
  auto e = std::exp(std::complex<double>(0, 1));
  printf("%.4f %.4f\n", e.real(), e.imag());
  auto p = std::polar(2.0, 0.5);
  printf("%.4f %.4f\n", p.real(), p.imag());
  std::cout << a << ' ' << std::conj(b) << '\n';
  printf("%d %d\n", a == b, a != b);
  std::complex<float> f = 2.f;
  f *= std::complex<float>(0, 1);
  printf("%g %g\n", f.real(), -f.imag());
  using namespace std::complex_literals;
  auto l = 3.0 + 4i;
  printf("%g %g\n", std::abs(l), std::sqrt(l).real());
  a.real(9);
  printf("%g\n", std::pow(a, 2).real());
}
