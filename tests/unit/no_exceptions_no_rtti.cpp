// ADDITIONAL_COMPILE_FLAGS: -std=c++17 -fno-exceptions -fno-rtti
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A program without exceptions and run-time type information.
#include <any>
#include <functional>
#include <iostream>
#include <memory>
#include <string>
#include <vector>
struct B {
  virtual ~B() {}
  virtual int f() const { return 1; }
};
struct D : B {
  int f() const override { return 2; }
};
int main() {
  std::any a = 5, b = std::string("text");
  std::cout << *std::any_cast<int>(&a) << std::any_cast<std::string &>(b)
            << (std::any_cast<long>(&a) == nullptr) << '\n';
  std::function<int(int)> f = [](int i) { return i + 1; };
  std::cout << f(1) << '\n';
  std::shared_ptr<B> p = std::make_shared<D>();
  std::cout << p->f() << std::static_pointer_cast<D>(p)->f() << '\n';
  std::vector<int> v(3, 4);
  std::cout << v.at(2) << '\n';
}
