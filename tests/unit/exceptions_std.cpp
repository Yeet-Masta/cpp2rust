// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <exception>
#include <functional>
#include <map>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>
struct G {
  const char *n;
  ~G() { printf("~%s\n", n); }
};
struct A {
  G g;
  A(const char *n, bool t) : g{n} {
    if (t)
      throw std::logic_error("A");
  }
};
struct Two {
  A a, b;
  Two(bool t) try : a("a", false), b("b", t) {
    printf("two\n");
  } catch (const std::logic_error &e) {
    printf("ctor caught %s\n", e.what());
  }
};
int ftb(int x) try {
  if (x)
    throw x;
  return 1;
} catch (int e) {
  printf("ftb %d\n", e);
  return 2;
}
struct MyError : std::runtime_error {
  int code;
  MyError(const std::string &m, int c) : std::runtime_error(m), code(c) {}
  const char *what() const noexcept override { return "mine"; }
};
struct Unc {
  ~Unc() { printf("uncaught %d\n", std::uncaught_exceptions()); }
};
template <class F> void attempt(F f) {
  try {
    f();
  } catch (const std::invalid_argument &e) {
    printf("ia %s\n", e.what());
  } catch (const std::exception &e) {
    printf("ex %s\n", e.what());
  }
}
struct Throwing {
  Throwing &operator=(int) { throw std::out_of_range("assign"); }
};
int main() {
  try {
    Two t(true);
  } catch (std::exception &e) {
    printf("main caught %s\n", e.what());
  }
  {
    Two t(false);
  }
  printf("%d %d\n", ftb(0), ftb(3));
  try {
    throw MyError("m", 3);
  } catch (std::runtime_error &e) {
    printf("%s %s\n", e.what(), e.std::runtime_error::what());
    auto *m = dynamic_cast<MyError *>(&e);
    printf("%d\n", m ? m->code : -1);
  }
  try {
    Unc u;
    throw 1;
  } catch (...) {
    printf("now %d\n", std::uncaught_exceptions());
  }
  attempt([] { throw std::invalid_argument("bad"); });
  attempt([] { throw std::overflow_error("over"); });
  attempt([] {
    Throwing t;
    t = 3;
  });
  std::exception_ptr p;
  printf("%d\n", p == nullptr);
  try {
    throw std::range_error("rng");
  } catch (...) {
    p = std::current_exception();
  }
  if (p)
    try {
      std::rethrow_exception(p);
    } catch (std::exception &e) {
      printf("again %s\n", e.what());
    }
  auto q = std::make_exception_ptr(5);
  try {
    std::rethrow_exception(q);
  } catch (int i) {
    printf("int %d\n", i);
  }
  std::function<void(int)> f = [](int x) {
    if (x > 1)
      throw std::to_string(x);
  };
  try {
    f(1);
    f(2);
  } catch (const std::string &s) {
    printf("s=%s\n", s.c_str());
  }
  try {
    auto u = std::make_unique<G>(G{"uniq"});
    std::vector<G> v;
    v.push_back(G{"vec"});
    std::shared_ptr<G> s(new G{"sh"});
    throw 'x';
  } catch (char c) {
    printf("%c\n", c);
  }
  std::string s = "abc";
  int n = 0;
  try {
    std::string moved = std::move(s);
    n = 4;
    throw n;
  } catch (int e) {
    printf("%zu %d\n", s.size(), e + n);
  }
  auto lam = [&](int x) -> int {
    try {
      if (x)
        throw x;
      return 10;
    } catch (int e) {
      return e;
    }
  };
  printf("%d %d\n", lam(0), lam(4));
  do {
    try {
      break;
    } catch (...) {
    }
  } while (true);
  std::map<int, int> m{{1, 2}};
  int total = 0;
  for (auto &[k, v] : m) {
    try {
      total += k;
      if (k == 1)
        continue;
    } catch (...) {
    }
    total += 100;
  }
  printf("%d\n", total);
}
