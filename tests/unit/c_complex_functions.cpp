// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The C functions of complex numbers in C++.
#include <iostream>
extern "C" double _Complex cacosh(double _Complex) noexcept;
extern "C" float _Complex cexpf(float _Complex) noexcept;
int main() {
  double _Complex z;
  __real__ z = 1.5;
  __imag__ z = 2.5;
  double _Complex r = cacosh(z);
  std::cout << __real__ r << ' ' << __imag__ r << '\n';
  float _Complex f = cexpf(__builtin_complex(1.5f, 0.5f));
  std::cout << __real__ f << ' ' << __imag__ f << '\n';
  f = __builtin_cexpf(__builtin_complex(1.5f, 0.5f));
  std::cout << __real__ f << ' ' << __imag__ f << '\n';
  long double _Complex l = __builtin_cexpl(__builtin_complex(1.5L, 0.5L));
  std::cout << (double)__real__ l << ' ' << (double)__imag__ l << '\n';
}
