// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <cstdio>
#include <functional>
#include <numeric>
#include <random>
#include <vector>
template <class D, class G> void show(const char *name, D d, G &g) {
  printf("%s", name);
  for (int i = 0; i < 6; ++i)
    printf(" %.9g", (double)d(g));
  printf("\n");
}
template <class G> void engines(const char *name) {
  G g;
  g();
  G h(77);
  h.discard(1000);
  printf("%s %llu %llu %llu %llu\n", name, (unsigned long long)g(),
         (unsigned long long)h(), (unsigned long long)G::min(),
         (unsigned long long)G::max());
}
template <class G> void all(G &g) {
  show("uint", std::uniform_int_distribution<int>(-5, 100), g);
  show("u8", std::uniform_int_distribution<unsigned short>(0, 65535), g);
  show("i64",
       std::uniform_int_distribution<long long>(-1000000000000ll,
                                                1000000000000ll),
       g);
  show("full", std::uniform_int_distribution<unsigned long>(), g);
  show("real", std::uniform_real_distribution<>(-1, 1), g);
  show("realf", std::uniform_real_distribution<float>(0, 3), g);
  show("exp", std::exponential_distribution<>(2), g);
  show("norm", std::normal_distribution<>(5, 2), g);
  show("normf", std::normal_distribution<float>(5, 2), g);
  show("logn", std::lognormal_distribution<>(0.5, 0.25), g);
  show("gamma", std::gamma_distribution<>(2.5, 1.5), g);
  show("gamma2", std::gamma_distribution<>(0.5, 1), g);
  show("chi", std::chi_squared_distribution<>(3), g);
  show("cauchy", std::cauchy_distribution<>(0, 1), g);
  show("fisher", std::fisher_f_distribution<>(3, 4), g);
  show("student", std::student_t_distribution<>(5), g);
  show("weibull", std::weibull_distribution<>(2, 3), g);
  show("ev", std::extreme_value_distribution<>(1, 2), g);
  show("geo", std::geometric_distribution<>(0.2), g);
  show("poisson", std::poisson_distribution<>(4.5), g);
  show("poisson2", std::poisson_distribution<>(50), g);
  show("binom", std::binomial_distribution<>(10, 0.3), g);
  show("negb", std::negative_binomial_distribution<>(5, 0.5), g);
  show("disc", std::discrete_distribution<>({1, 5, 2, 0, 3}), g);
  show("bern", std::bernoulli_distribution(0.7), g);
}
int main() {
  engines<std::mt19937>("mt");
  engines<std::mt19937_64>("mt64");
  engines<std::minstd_rand0>("min0");
  engines<std::minstd_rand>("min");
  engines<std::ranlux24_base>("r24b");
  engines<std::ranlux24>("r24");
  engines<std::ranlux48>("r48");
  engines<std::knuth_b>("knuth");
  std::mt19937 a(1);
  all(a);
  std::mt19937_64 b(2);
  all(b);
  std::minstd_rand c(3);
  all(c);
  std::seed_seq seq{1, 2, 3};
  std::mt19937 s(seq);
  printf("%u\n", (unsigned)s());
  std::vector<int> v(101);
  std::iota(v.begin(), v.end(), 0);
  std::shuffle(v.begin(), v.end(), a);
  for (int x : v)
    printf("%d ", x);
  printf("\n");
  std::shuffle(v.begin(), v.begin() + 10, c);
  std::shuffle(v.begin(), v.end(), b);
  long h = 0;
  for (int x : v)
    h = h * 31 % 1000003 + x;
  printf("%ld\n", h);
  auto dice = std::bind(std::uniform_int_distribution<int>(1, 6), std::ref(a));
  printf("%d %d\n", dice(), dice());
  std::random_device rd;
  std::mt19937 r(rd());
  printf("%d\n", std::uniform_int_distribution<>(0, 9)(r) < 10);
  std::mt19937 c1(5), c2(5);
  printf("%d", c1 == c2);
  c1();
  printf("%d\n", c1 == c2);
}
