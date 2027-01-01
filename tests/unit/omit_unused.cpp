// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// TRANSLATION_FLAGS: -omit-unused

// What main doesn't use is left out.
#include <algorithm>
#include <cstdio>
#include <vector>

static int unused_helper() { return 1; }
inline int unused() { return unused_helper(); }

struct Unused {
  int value;
  int get() const { return value; }
};
static int use_unused(const Unused &u) { return u.get(); }

static int log_count = 0;
static int log_creation() { return ++log_count; }
// Initialized before main even if it isn't used.
static int created = log_creation();

enum Color { kRed, kGreen };

struct Shape {
  virtual ~Shape() {}
  virtual int area() const = 0;
  int twice() const { return 2 * area(); }
  int thrice() const { return 3 * area(); }
};

struct Square : Shape {
  int side;
  explicit Square(int side) : side(side) {}
  Square(int a, int b) : side(a + b) {}
  int area() const override { return compute(); }
  bool operator<(const Square &other) const { return side < other.side; }
  bool operator>(const Square &other) const { return side > other.side; }

private:
  // Only used by a virtual function.
  int compute() const { return side * side; }
};

template <class T> struct Box {
  T value;
  T get() const { return value; }
  auto unused_get() const { return Box<Unused>{{get()}}; }
};
template <class T>
auto pick(const Box<T> &box) -> decltype(box.unused_get(), 1) {
  return box.get();
}

using Callback = int (*)(int);
static int increment(int x) { return x + 1; }
static int decrement(int x) { return x - 1; }
static const Callback callbacks[] = {increment};

int main() {
  std::vector<Square> squares = {Square(3), Square(2)};
  squares.emplace_back(4);
  std::sort(squares.begin(), squares.end());
  const Shape &shape = squares[0];
  std::printf("%d %d\n", shape.twice(), squares[1].side);
  std::printf("%d %d %d\n", pick(Box<int>{5}), callbacks[0](kGreen), log_count);
}
