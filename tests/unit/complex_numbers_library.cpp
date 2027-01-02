// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of std::complex.
#include <complex>
#include <iomanip>
#include <iostream>
#include <limits>
#include <sstream>
template <class T> void functions() {
  using C = std::complex<T>;
  const C values[] = {C(T(1.5), T(-0.5)), C(T(-2), T(0)), C(T(0), T(3)),
                      C(T(-0.25), T(2))};
  for (auto z : values) {
    std::cout << exp(z) << log(z) << log10(z) << sqrt(z) << '\n';
    std::cout << sin(z) << cos(z) << tan(z) << asin(z) << acos(z) << atan(z)
              << '\n';
    std::cout << sinh(z) << cosh(z) << tanh(z) << asinh(z) << acosh(z)
              << atanh(z) << '\n';
    std::cout << abs(z) << ' ' << arg(z) << ' ' << norm(z) << conj(z) << proj(z)
              << '\n';
    std::cout << pow(z, z) << pow(z, T(2)) << pow(T(2), z) << pow(z, 3) << '\n';
  }
}
int main() {
  functions<float>();
  functions<double>();
  std::cout << std::setprecision(17);
  functions<double>();
  const double inf = std::numeric_limits<double>::infinity();
  std::complex<double> i(inf, inf), one(1, 0), zero;
  std::cout << i * one << one / zero << zero / one << one / i << proj(i)
            << '\n';
  std::istringstream in(" 1 (2) ( 2.0 , 0.5 ) (3;");
  std::complex<double> a, b, c, d(7, 7);
  in >> a >> b >> c;
  std::cout << a << b << c << bool(in);
  in >> d;
  std::cout << d << in.fail() << '\n';
  std::cout << std::setw(12) << std::setprecision(3)
            << std::complex<float>(1, 2) << '|' << '\n';
  std::cout << std::real(3) << std::imag(2.5) << std::arg(-1) << std::norm(3)
            << std::conj(4.5f) << std::proj(2) << '\n';
  static_assert(std::is_same<decltype(std::pow(std::complex<float>(), 2.0)),
                             std::complex<double>>::value,
                "");
  static_assert(
      !std::is_convertible<std::complex<double>, std::complex<float>>::value,
      "");
}
