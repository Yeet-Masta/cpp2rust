// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The macros choose the function with _Generic, so that the program calls it.
#ifndef CPP2RUST_LIBRARY_TGMATH_H
#define CPP2RUST_LIBRARY_TGMATH_H

#ifdef __cplusplus
#include_next <tgmath.h>
#else
#include <complex.h>
#include <math.h>

#pragma GCC system_header

// A number of the type of x, or a double if it is an integer.
#define __cpp2rust_tg_number(x)                                                \
  _Generic((x),                                                                \
      float: 0.0f,                                                             \
      long double: 0.0L,                                                       \
      float _Complex: (float _Complex)0,                                       \
      double _Complex: (double _Complex)0,                                     \
      long double _Complex: (long double _Complex)0,                           \
      default: 0.0)

#define __cpp2rust_tg_real(name, number)                                       \
  _Generic((number), float: name##f, long double: name##l, default: name)

#define __cpp2rust_tg_any(name, cname, number)                                 \
  _Generic((number),                                                           \
      float: name##f,                                                          \
      long double: name##l,                                                    \
      float _Complex: cname##f,                                                \
      double _Complex: cname,                                                  \
      long double _Complex: cname##l,                                          \
      default: name)

#define __cpp2rust_tg_complex(name, number)                                    \
  _Generic((number),                                                           \
      float: name##f,                                                          \
      long double: name##l,                                                    \
      float _Complex: name##f,                                                 \
      long double _Complex: name##l,                                           \
      default: name)

#define __cpp2rust_tg_sum(x, y)                                                \
  (__cpp2rust_tg_number(x) + __cpp2rust_tg_number(y))

#undef acos
#define acos(x) __cpp2rust_tg_any(acos, cacos, x)(x)
#undef asin
#define asin(x) __cpp2rust_tg_any(asin, casin, x)(x)
#undef atan
#define atan(x) __cpp2rust_tg_any(atan, catan, x)(x)
#undef acosh
#define acosh(x) __cpp2rust_tg_any(acosh, cacosh, x)(x)
#undef asinh
#define asinh(x) __cpp2rust_tg_any(asinh, casinh, x)(x)
#undef atanh
#define atanh(x) __cpp2rust_tg_any(atanh, catanh, x)(x)
#undef cos
#define cos(x) __cpp2rust_tg_any(cos, ccos, x)(x)
#undef sin
#define sin(x) __cpp2rust_tg_any(sin, csin, x)(x)
#undef tan
#define tan(x) __cpp2rust_tg_any(tan, ctan, x)(x)
#undef cosh
#define cosh(x) __cpp2rust_tg_any(cosh, ccosh, x)(x)
#undef sinh
#define sinh(x) __cpp2rust_tg_any(sinh, csinh, x)(x)
#undef tanh
#define tanh(x) __cpp2rust_tg_any(tanh, ctanh, x)(x)
#undef exp
#define exp(x) __cpp2rust_tg_any(exp, cexp, x)(x)
#undef log
#define log(x) __cpp2rust_tg_any(log, clog, x)(x)
#undef sqrt
#define sqrt(x) __cpp2rust_tg_any(sqrt, csqrt, x)(x)
#undef fabs
#define fabs(x) __cpp2rust_tg_any(fabs, cabs, x)(x)
#undef pow
#define pow(x, y) __cpp2rust_tg_any(pow, cpow, __cpp2rust_tg_sum(x, y))(x, y)

#undef cbrt
#define cbrt(x) __cpp2rust_tg_real(cbrt, x)(x)
#undef ceil
#define ceil(x) __cpp2rust_tg_real(ceil, x)(x)
#undef erf
#define erf(x) __cpp2rust_tg_real(erf, x)(x)
#undef erfc
#define erfc(x) __cpp2rust_tg_real(erfc, x)(x)
#undef exp2
#define exp2(x) __cpp2rust_tg_real(exp2, x)(x)
#undef expm1
#define expm1(x) __cpp2rust_tg_real(expm1, x)(x)
#undef floor
#define floor(x) __cpp2rust_tg_real(floor, x)(x)
#undef ilogb
#define ilogb(x) __cpp2rust_tg_real(ilogb, x)(x)
#undef lgamma
#define lgamma(x) __cpp2rust_tg_real(lgamma, x)(x)
#undef llrint
#define llrint(x) __cpp2rust_tg_real(llrint, x)(x)
#undef llround
#define llround(x) __cpp2rust_tg_real(llround, x)(x)
#undef log10
#define log10(x) __cpp2rust_tg_real(log10, x)(x)
#undef log1p
#define log1p(x) __cpp2rust_tg_real(log1p, x)(x)
#undef log2
#define log2(x) __cpp2rust_tg_real(log2, x)(x)
#undef logb
#define logb(x) __cpp2rust_tg_real(logb, x)(x)
#undef lrint
#define lrint(x) __cpp2rust_tg_real(lrint, x)(x)
#undef lround
#define lround(x) __cpp2rust_tg_real(lround, x)(x)
#undef nearbyint
#define nearbyint(x) __cpp2rust_tg_real(nearbyint, x)(x)
#undef rint
#define rint(x) __cpp2rust_tg_real(rint, x)(x)
#undef round
#define round(x) __cpp2rust_tg_real(round, x)(x)
#undef tgamma
#define tgamma(x) __cpp2rust_tg_real(tgamma, x)(x)
#undef trunc
#define trunc(x) __cpp2rust_tg_real(trunc, x)(x)
#undef frexp
#define frexp(x, y) __cpp2rust_tg_real(frexp, x)(x, y)
#undef ldexp
#define ldexp(x, y) __cpp2rust_tg_real(ldexp, x)(x, y)
#undef nexttoward
#define nexttoward(x, y) __cpp2rust_tg_real(nexttoward, x)(x, y)
#undef scalbln
#define scalbln(x, y) __cpp2rust_tg_real(scalbln, x)(x, y)
#undef scalbn
#define scalbn(x, y) __cpp2rust_tg_real(scalbn, x)(x, y)
#undef atan2
#define atan2(x, y) __cpp2rust_tg_real(atan2, __cpp2rust_tg_sum(x, y))(x, y)
#undef copysign
#define copysign(x, y)                                                         \
  __cpp2rust_tg_real(copysign, __cpp2rust_tg_sum(x, y))(x, y)
#undef fdim
#define fdim(x, y) __cpp2rust_tg_real(fdim, __cpp2rust_tg_sum(x, y))(x, y)
#undef fmax
#define fmax(x, y) __cpp2rust_tg_real(fmax, __cpp2rust_tg_sum(x, y))(x, y)
#undef fmin
#define fmin(x, y) __cpp2rust_tg_real(fmin, __cpp2rust_tg_sum(x, y))(x, y)
#undef fmod
#define fmod(x, y) __cpp2rust_tg_real(fmod, __cpp2rust_tg_sum(x, y))(x, y)
#undef hypot
#define hypot(x, y) __cpp2rust_tg_real(hypot, __cpp2rust_tg_sum(x, y))(x, y)
#undef nextafter
#define nextafter(x, y)                                                        \
  __cpp2rust_tg_real(nextafter, __cpp2rust_tg_sum(x, y))(x, y)
#undef remainder
#define remainder(x, y)                                                        \
  __cpp2rust_tg_real(remainder, __cpp2rust_tg_sum(x, y))(x, y)
#undef remquo
#define remquo(x, y, z)                                                        \
  __cpp2rust_tg_real(remquo, __cpp2rust_tg_sum(x, y))(x, y, z)
#undef fma
#define fma(x, y, z)                                                           \
  __cpp2rust_tg_real(fma, __cpp2rust_tg_sum(x, y) +                            \
                              __cpp2rust_tg_number(z))(x, y, z)

#undef carg
#define carg(x) __cpp2rust_tg_complex(carg, x)(x)
#undef cimag
#define cimag(x) __cpp2rust_tg_complex(cimag, x)(x)
#undef conj
#define conj(x) __cpp2rust_tg_complex(conj, x)(x)
#undef cproj
#define cproj(x) __cpp2rust_tg_complex(cproj, x)(x)
#undef creal
#define creal(x) __cpp2rust_tg_complex(creal, x)(x)
#endif

#endif
