// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <complex.h> in C, which C++ doesn't declare, but of which
// there are built-in functions.
#ifndef _CPP2RUST_C_COMPLEX_H
#define _CPP2RUST_C_COMPLEX_H 1

#define __CPP2RUST_DECLARE(type, name, ...)                                    \
  extern "C" type name(__VA_ARGS__) noexcept(true);
#define __CPP2RUST___CPP2RUST_DECLARE_PART(name)                               \
  __CPP2RUST_DECLARE(double, name, double _Complex)                            \
  __CPP2RUST_DECLARE(float, name##f, float _Complex)                           \
  __CPP2RUST_DECLARE(long double, name##l, long double _Complex)
#define __CPP2RUST___CPP2RUST_DECLARE_FUNCTION(name)                           \
  __CPP2RUST_DECLARE(double _Complex, name, double _Complex)                   \
  __CPP2RUST_DECLARE(float _Complex, name##f, float _Complex)                  \
  __CPP2RUST_DECLARE(long double _Complex, name##l, long double _Complex)

__CPP2RUST___CPP2RUST_DECLARE_PART(cabs)
__CPP2RUST___CPP2RUST_DECLARE_PART(carg)
__CPP2RUST___CPP2RUST_DECLARE_PART(creal)
__CPP2RUST___CPP2RUST_DECLARE_PART(cimag)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(cacos)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(casin)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(catan)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(ccos)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(csin)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(ctan)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(cacosh)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(casinh)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(catanh)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(ccosh)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(csinh)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(ctanh)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(cexp)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(clog)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(csqrt)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(conj)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(cproj)
__CPP2RUST___CPP2RUST_DECLARE_FUNCTION(clog10)
__CPP2RUST_DECLARE(double _Complex, cpow, double _Complex, double _Complex)
__CPP2RUST_DECLARE(float _Complex, cpowf, float _Complex, float _Complex)
__CPP2RUST_DECLARE(long double _Complex, cpowl, long double _Complex,
                   long double _Complex)

#undef __CPP2RUST_DECLARE_FUNCTION
#undef __CPP2RUST_DECLARE_PART
#undef __CPP2RUST_DECLARE

#endif
