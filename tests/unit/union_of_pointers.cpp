// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <map>
#include <string>
#include <vector>
class J {
  enum K { N, D, S, O } k_ = N;
  union {
    double d_;
    std::string *s_;
    std::map<std::string, J> *o_;
  };

public:
  J() : d_(0) {}
  J(int i) : k_(D), d_(i) {}
  J(const char *s) : k_(S), s_(new std::string(s)) {}
  J(std::map<std::string, J> o)
      : k_(O), o_(new std::map<std::string, J>(std::move(o))) {}
  J(const J &j) : k_(j.k_), d_(0) {
    switch (k_) {
    case S:
      s_ = new std::string(*j.s_);
      break;
    case O:
      o_ = new std::map<std::string, J>(*j.o_);
      break;
    default:
      d_ = j.d_;
    }
  }
  ~J() {
    if (k_ == S)
      delete s_;
    else if (k_ == O)
      delete o_;
  }
  int k() const { return k_; }
};
int main() {
  J a("x");
  J b = a;
  std::cout << b.k() << '\n';
  J c(std::map<std::string, J>{{"a", 1}, {"b", "q"}});
  J d = c;
  std::cout << d.k() << '\n';
}
