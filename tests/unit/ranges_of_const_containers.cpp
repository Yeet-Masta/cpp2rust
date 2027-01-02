// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Vectors of classes of the program made from ranges of const ones.
#include <cstdio>
#include <iterator>
#include <list>
#include <string>
#include <vector>
struct Value {
  std::string text;
  Value(double d) : text(std::to_string(d)) {}
  Value(const Value &o) : text(o.text + "c") {}
  Value(Value &&o) noexcept : text(std::move(o.text)) {}
  Value &operator=(const Value &) = default;
  Value &operator=(Value &&) = default;
};
struct Wrap {
  const Value &ref;
  operator Value() const { return ref; }
};
struct Path {
  std::vector<Value> parts;
  void append(const Path &o) {
    parts.insert(parts.cend(), o.parts.begin(), o.parts.end());
  }
  void prepend(Path &&o) {
    parts.insert(parts.begin(), std::make_move_iterator(o.parts.begin()),
                 std::make_move_iterator(o.parts.end()));
  }
};
int main() {
  const std::vector<double> numbers{1, 2};
  std::vector<Value> from(numbers.begin(), numbers.end());
  const std::vector<Value> copy(from.begin(), from.end());
  std::vector<Value> again(copy.begin(), copy.end());
  std::vector<Value> c2(copy.cbegin(), copy.cend());
  std::vector<Wrap> wraps{{from[0]}, {from[1]}};
  std::vector<Value> unwrapped(wraps.begin(), wraps.end());
  Path p, q;
  p.parts.push_back(3.0);
  q.append(p);
  q.append(p);
  q.prepend(std::move(p));
  std::list<Value> l(copy.begin(), copy.end());
  std::vector<Value> assigned;
  assigned.assign(copy.begin(), copy.end());
  assigned.assign(l.begin(), l.end());
  for (auto *v : {&from, &again, &c2, &unwrapped, &q.parts, &assigned}) {
    for (auto &e : *v)
      printf("%s ", e.text.c_str());
    printf("\n");
  }
}
