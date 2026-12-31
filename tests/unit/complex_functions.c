// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <tgmath.h>

static void show(const char *name, double complex z) {
  printf("%s %.6f %.6f\n", name, creal(z) + 0.0, cimag(z) + 0.0);
}

#define SHOW(name, z)                                                          \
  show(#name, name(z)), show(#name "f", name##f(z)), show(#name "l", name##l(z))

int main(void) {
  double complex z = 0.5 + 0.25 * I;
  SHOW(cacos, z);
  SHOW(casin, z);
  SHOW(catan, z);
  SHOW(ccos, z);
  SHOW(csin, z);
  SHOW(ctan, z);
  SHOW(cacosh, z);
  SHOW(casinh, z);
  SHOW(catanh, z);
  SHOW(ccosh, z);
  SHOW(csinh, z);
  SHOW(ctanh, z);
  SHOW(cexp, z);
  SHOW(clog, z);
  SHOW(csqrt, z);
  SHOW(conj, z);
  SHOW(cproj, z);
  SHOW(cabs, z);
  SHOW(carg, z);
  SHOW(creal, z);
  SHOW(cimag, z);
  show("cpow", cpow(z, 2 - I));
  show("cpowf", cpowf(z, 2 - I));
  show("cpowl", cpowl(z, 2 - I));

  // The macros of tgmath.h choose the function for the type.
  float f = 2;
  float complex zf = z;
  show("sqrt", sqrt(z));
  show("sqrt", sqrt(zf));
  printf("%.6f %zu %zu\n", sqrt(f), sizeof(sqrt(f)), sizeof(sqrt(2)));
  show("pow", pow(f, z));
  printf("%.6f %.6f %.6f\n", fabs(z), exp(1), atan2(f, 1.0));
  double complex (*function)(double complex) = csin;
  show("pointer", function(z));
  return 0;
}
