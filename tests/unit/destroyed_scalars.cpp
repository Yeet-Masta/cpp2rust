// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The object of a destructor call is evaluated even if it has no destructor.
#include <cstdio>
#include <memory>

struct Plain {
  int value;
};

struct Counted {
  static int live;
  Counted() { ++live; }
  ~Counted() { --live; }
};
int Counted::live = 0;

template <typename T> struct Stack {
  T data[4];
  int size = 4;
  void pop() { data[--size].~T(); }
  void pop_through_pointer() { (data + --size)->~T(); }
  T *next(int &calls) {
    ++calls;
    return &data[0];
  }
};

template <typename T> static void test(const char *name) {
  Stack<T> *stack = new Stack<T>();
  stack->pop();
  stack->pop_through_pointer();
  int calls = 0;
  stack->next(calls)->~T();
  (*stack->next(calls)).~T();
  (calls > 1 ? stack->pop() : stack->pop_through_pointer());
  std::printf("%s %d %d\n", name, stack->size, calls);
  T *last = &stack->data[2];
  (last++)->~T();
  (++calls, last--)->~T();
  std::printf("%d %d\n", last == &stack->data[2], calls);
}

using Pointer = int *;

int main() {
  test<int>("int");
  test<double>("double");
  test<Pointer>("pointer");
  test<Plain>("struct");
  test<Counted>("counted");
  std::printf("%d\n", Counted::live);
  int numbers[3] = {1, 2, 3};
  int *p = numbers;
  std::destroy_at(p++);
  std::printf("%d\n", *p);
}
