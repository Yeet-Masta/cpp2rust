// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The mathematical special functions of C++17.
#include <cmath>
#include <cstdio>
#include <stdexcept>
int main() {
  printf("%.9g %.9g %.6g\n", std::laguerre(4, 1.5),
         std::assoc_laguerre(4u, 2u, 1.5), (double)std::laguerref(3, 0.5f));
  printf("%.9g %.9g %.9g\n", std::legendre(5, 0.3),
         std::assoc_legendre(5, 2, 0.3), std::sph_legendre(5, 2, 0.3));
  printf("%.9g %.9g %.9g\n", std::hermite(7, 1.1), std::beta(2.5, 3.5),
         std::beta(120, 90.5));
  printf("%.9g %.9g %.9g\n", std::comp_ellint_1(0.5), std::comp_ellint_2(0.5),
         std::comp_ellint_3(0.5, 0.25));
  printf("%.9g %.9g %.9g\n", std::ellint_1(0.5, 2.0), std::ellint_2(0.5, 2.0),
         std::ellint_3(0.5, 0.25, 2.0));
  printf("%.9g %.9g %.9g %.9g\n", std::expint(-3.0), std::expint(0.5),
         std::expint(50.0), std::expint(3));
  printf("%.9g %.9g %.9g %.9g\n", std::riemann_zeta(2), std::riemann_zeta(-3.5),
         std::riemann_zeta(0.5), std::riemann_zeta(0.0));
  for (double x : {0.5, 1.9, 5.0, 40.0}) {
    printf("%.9g %.9g %.9g %.9g\n", std::cyl_bessel_j(1.25, x),
           std::cyl_neumann(1.25, x), std::cyl_bessel_i(1.25, x),
           std::cyl_bessel_k(1.25, x));
    printf("%.9g %.9g\n", std::sph_bessel(3, x), std::sph_neumann(3, x));
  }
  printf("%d %g %g\n", std::isnan(std::expint(std::nan(""))),
         std::cyl_neumann(1, 0.0), (double)std::cyl_bessel_kl(0, 2));
  try {
    printf("%g\n", std::legendre(2, 1.5));
    std::comp_ellint_1(1.5);
  } catch (const std::domain_error &) {
    puts("domain error");
  }
}
