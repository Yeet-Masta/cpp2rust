// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The state of engines and distributions, and all distributions.
#include <iostream>
#include <random>
#include <sstream>
template <class E> void engine(const char *name) {
  std::seed_seq seq{1, 2, 3};
  E a(seq), b;
  a.discard(5);
  std::stringstream s;
  s << a;
  s >> b;
  std::cout << name << ' ' << (a == b) << (a != b) << ' ' << a() << ' ' << b()
            << ' ' << s.str().size() << '\n';
  a.seed(7);
  b.seed();
  std::cout << a() << ' ' << b() << (a == b) << '\n';
}
template <class D> void dist(D d) {
  std::mt19937 g;
  D e;
  d(g);
  std::stringstream s;
  s << d;
  s >> e;
  std::cout << s.str() << ' ' << (d == e) << (d != e) << ' '
            << (d.param() == e.param()) << ' ';
  for (int i = 0; i < 4; ++i)
    std::cout << d(g) << ' ';
  std::cout << d.min() << ' ' << d.max() << '\n';
}
int main() {
  engine<std::minstd_rand>("minstd");
  engine<std::mt19937>("mt");
  engine<std::mt19937_64>("mt64");
  engine<std::ranlux24>("r24");
  engine<std::ranlux48>("r48");
  engine<std::knuth_b>("knuth");
  engine<std::ranlux48_base>("r48b");
  engine<std::independent_bits_engine<std::minstd_rand0, 31, uint_fast32_t>>(
      "bits31");
  engine<std::independent_bits_engine<std::mt19937, 12, unsigned>>("bits12");
  engine<std::independent_bits_engine<std::mt19937, 64, unsigned long>>(
      "bits64");
  dist(std::uniform_int_distribution<>(3, 9));
  dist(std::uniform_real_distribution<>(1, 2));
  dist(std::bernoulli_distribution(0.3));
  dist(std::exponential_distribution<>(2));
  dist(std::normal_distribution<>(1, 3));
  dist(std::normal_distribution<float>(1, 3));
  dist(std::lognormal_distribution<>(0.5, 0.25));
  dist(std::gamma_distribution<>(2, 3));
  dist(std::chi_squared_distribution<>(4));
  dist(std::cauchy_distribution<>(1, 2));
  dist(std::fisher_f_distribution<>(3, 4));
  dist(std::student_t_distribution<>(5));
  dist(std::weibull_distribution<>(1, 2));
  dist(std::extreme_value_distribution<>(1, 2));
  dist(std::geometric_distribution<>(0.25));
  dist(std::poisson_distribution<>(20));
  dist(std::negative_binomial_distribution<>(3, 0.5));
  dist(std::discrete_distribution<>{1, 2, 3, 4});
  double b[] = {0, 1, 4, 6}, w[] = {1, 2, 3, 2};
  dist(std::piecewise_constant_distribution<>(b, b + 4, w));
  dist(std::piecewise_constant_distribution<>({1, 2, 5},
                                              [](double x) { return x * x; }));
  dist(std::piecewise_constant_distribution<>(4, 0.0, 8.0,
                                              [](double x) { return x + 1; }));
  dist(std::piecewise_linear_distribution<>(b, b + 4, w));
  dist(std::piecewise_linear_distribution<>({1, 2, 5},
                                            [](double x) { return x * x; }));
  dist(std::piecewise_linear_distribution<>());
  dist(std::piecewise_linear_distribution<>(4, 0.0, 8.0,
                                            [](double x) { return x + 1; }));
  std::wstringstream ws;
  std::minstd_rand wr(9), wq;
  ws << wr;
  ws >> wq;
  std::cout << (wr == wq) << '\n';
}
