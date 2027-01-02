// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Calls through references to functions, and functions named like those of C.
#include <cstdio>
#include <cstring>
extern "C" int atoi(const char *s);
namespace own {
int atoi(const char *s);
int strlen(const char *s);
} // namespace own
int own::atoi(const char *s) { return ::atoi(s) + 1; }
int own::strlen(const char *s) { return ::strlen(s) * 2; }

template <class T> int size_of() { return sizeof(T); }
template <class T> class Friendly {
  friend int size_of<char>();

public:
  int size() { return size_of<char>(); }
};

typedef int (*Function)(int);
int one(int x) { return x + 1; }
int two(int x) { return x + 2; }
Function table[] = {one, two};
const Function &get(int i) { return table[i]; }
struct Callable {
  const Function function;
  Callable(Function function) : function(function) {}
  operator const Function &() { return function; }
};

struct Shape {
  virtual int area() = 0;
};
struct Square : Shape {
  int side = 3;
  int area() { return side * side; }
};

struct Counted {
  static int copies;
  Counted() {}
  Counted(const Counted &) { ++copies; }
  Counted(Counted &&) {}
};
int Counted::copies = 0;
struct Empty {
  Empty(Counted) {}
};
struct Inheriting : Empty {
  using Empty::Empty;
};

int main() {
  printf("%d %d\n", own::atoi("41"), own::strlen("abc"));
  Friendly<int> friendly;
  printf("%d\n", friendly.size());
  Callable callable(two);
  printf("%d %d %d\n", get(0)(1), get(1)(1), callable(5));
  Square *square = new Square;
  printf("%d\n", static_cast<Shape *>(square)->area());
  delete square;
  Inheriting inheriting(Counted{});
  Counted counted;
  Inheriting copying(counted);
  printf("%d\n", Counted::copies);
}
