// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [rand.dist.uni.int]. The numbers of libstdc++ are generated.
#ifndef _GLIBCXX_BITS_UNIFORM_INT_DIST_H
#define _GLIBCXX_BITS_UNIFORM_INT_DIST_H 1

#if __cplusplus >= 201103L
#include <limits>
#include <type_traits>
#if __cplusplus >= 202002L
#include <concepts>
#endif

// Not a system header, even if one includes it.
# 18 "bits/uniform_int_dist.h"
namespace std {
#if __cplusplus >= 202002L
template <class G>
concept uniform_random_bit_generator =
    invocable<G &> && unsigned_integral<invoke_result_t<G &>> && requires {
      { G::min() } -> same_as<invoke_result_t<G &>>;
      { G::max() } -> same_as<invoke_result_t<G &>>;
      requires bool_constant<(G::min() < G::max())>::value;
    };
#endif

// A number below range, from one of all the numbers of Uint (Lemire).
template <class Wide, class Uint, class Generator>
Uint __random_below(Generator &g, Uint range) {
  Wide product = static_cast<Wide>(static_cast<Uint>(g())) * range;
  Uint low = static_cast<Uint>(product);
  if (low < range) {
    const Uint threshold = static_cast<Uint>(-range) % range;
    while (low < threshold) {
      product = static_cast<Wide>(static_cast<Uint>(g())) * range;
      low = static_cast<Uint>(product);
    }
  }
  return static_cast<Uint>(product >> numeric_limits<Uint>::digits);
}

// A number up to range, of a type that holds the numbers of the generator.
template <class Uint, class Generator>
Uint __random_up_to(Generator &g, Uint range) {
  const Uint generated =
      static_cast<Uint>(Generator::max()) - static_cast<Uint>(Generator::min());
  if (generated > range) {
    const Uint n = range + 1;
    if (generated == 0xffffffffffffffffu) {
      return static_cast<Uint>(
          std::__random_below<unsigned __int128, unsigned long>(
              g, static_cast<unsigned long>(n)));
    }
    if (generated == 0xffffffffu) {
      return static_cast<Uint>(std::__random_below<unsigned long, unsigned int>(
          g, static_cast<unsigned int>(n)));
    }
    const Uint scale = generated / n;
    const Uint end = n * scale;
    Uint result = static_cast<Uint>(g()) - static_cast<Uint>(Generator::min());
    while (result >= end) {
      result = static_cast<Uint>(g()) - static_cast<Uint>(Generator::min());
    }
    return result / scale;
  }
  if (generated < range) {
    const Uint n = generated + 1;
    while (true) {
      const Uint high = n * std::__random_up_to<Uint>(g, range / n);
      const Uint result =
          high + (static_cast<Uint>(g()) - static_cast<Uint>(Generator::min()));
      if (result <= range && result >= high) {
        return result;
      }
    }
  }
  return static_cast<Uint>(g()) - static_cast<Uint>(Generator::min());
}

template <class Int = int> class uniform_int_distribution {
public:
  typedef Int result_type;
  class param_type {
  public:
    typedef uniform_int_distribution distribution_type;
    param_type() : param_type(0) {}
    explicit param_type(Int a, Int b = numeric_limits<Int>::max())
        : a_(a), b_(b) {}
    Int a() const { return a_; }
    Int b() const { return b_; }
    friend bool operator==(const param_type &x, const param_type &y) {
      return x.a_ == y.a_ && x.b_ == y.b_;
    }
    friend bool operator!=(const param_type &x, const param_type &y) {
      return !(x == y);
    }

  private:
    Int a_;
    Int b_;
  };

  uniform_int_distribution() : uniform_int_distribution(0) {}
  explicit uniform_int_distribution(Int a, Int b = numeric_limits<Int>::max())
      : param_(a, b) {}
  explicit uniform_int_distribution(const param_type &param) : param_(param) {}
  void reset() {}
  Int a() const { return param_.a(); }
  Int b() const { return param_.b(); }
  param_type param() const { return param_; }
  void param(const param_type &param) { param_ = param; }
  Int min() const { return a(); }
  Int max() const { return b(); }
  template <class Generator> Int operator()(Generator &g) {
    return (*this)(g, param_);
  }
  template <class Generator>
  Int operator()(Generator &g, const param_type &param) {
    typedef typename common_type<typename Generator::result_type,
                                 typename make_unsigned<Int>::type>::type Uint;
    const Uint range =
        static_cast<Uint>(param.b()) - static_cast<Uint>(param.a());
    return static_cast<Int>(std::__random_up_to<Uint>(g, range) +
                            static_cast<Uint>(param.a()));
  }
  friend bool operator==(const uniform_int_distribution &x,
                         const uniform_int_distribution &y) {
    return x.param_ == y.param_;
  }

  friend bool operator!=(const uniform_int_distribution &x,
                         const uniform_int_distribution &y) {
    return !(x == y);
  }

private:
  param_type param_;
};
} // namespace std
#endif
#endif
