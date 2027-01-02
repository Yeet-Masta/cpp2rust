// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The copy constructor of an abstract class that no program code uses.
#include <cstdio>
#include <memory>
struct Value : std::enable_shared_from_this<Value> {
  virtual ~Value() = default;
  virtual std::shared_ptr<Value> clone() const = 0;
  virtual int get() const = 0;
};
template <class T> struct Standard : Value {
  T value{};
  Standard() = default;
  explicit Standard(T v) : value(v) {}
  // The base is constructed by default.
  Standard(const Standard &other) { value = other.value + 1; }
  std::shared_ptr<Value> clone() const override {
    return std::make_shared<Standard>(*this);
  }
  int get() const override { return value; }
};
int main() {
  std::shared_ptr<Value> a = std::make_shared<Standard<int>>(4);
  auto b = a->clone();
  auto c = b->shared_from_this();
  printf("%d %d %ld\n", a->get(), c->get(), b.use_count());
}
