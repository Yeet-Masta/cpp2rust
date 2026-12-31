// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of a class that are defined after it, and the assignment operators
// that don't return a reference to the object.

#include <cassert>

struct Handle {
  int *p;
  Handle();
  Handle(const Handle &other);
  template <class T> Handle(const Handle &other, T *next);
  const Handle &operator=(const Handle &other);
  bool operator==(const Handle &other) const;
  bool operator<(const Handle &other) const;
  template <class T> int get(T *next) const;
};
struct One {
  int value = 1;
};
struct Two {
  int value = 2;
};
int cells[8];

Handle::Handle() : p(cells) {}
Handle::Handle(const Handle &other) : p(other.p) {}
template <class T>
Handle::Handle(const Handle &other, T *next) : p(other.p + next->value) {
  delete next;
}
const Handle &Handle::operator=(const Handle &other) {
  p = other.p;
  return *this;
}
bool Handle::operator==(const Handle &other) const { return p == other.p; }
bool Handle::operator<(const Handle &other) const { return p < other.p; }
template <class T> int Handle::get(T *next) const {
  return static_cast<int>(p - cells) + next->value;
}

int main() {
  Handle a;
  Handle b(a, new One);
  Handle c(b, new Two);
  One one;
  Two two;
  assert(c.get(&one) == 4);
  assert(c.get(&two) == 5);
  assert(a < b && !(c < b) && !(a == b));
  const Handle &assigned = (a = c);
  assert(a == c && &assigned == &a);
  return 0;
}
