// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Allocations that are larger than the memory.
#include <cstdio>
#include <deque>
#include <memory>
#include <new>
#include <stdexcept>
#include <string>
#include <vector>
struct Big {
  long x[4];
};
template <class F> void run(const char *name, F f) {
  try {
    f();
    printf("%s none\n", name);
  } catch (const std::length_error &e) {
    printf("%s length %s\n", name, e.what());
  } catch (const std::bad_alloc &e) {
    printf("%s alloc %s\n", name, e.what());
  }
}
int main(int argc, char **) {
  setvbuf(stdout, nullptr, _IONBF, 0);
  volatile size_t huge = (size_t(1) << 61) * argc;
  size_t n = huge;
  run("new", [&] {
    int *p = new int[n];
    printf("%p\n", (void *)p);
  });
  run("opnew", [&] {
    void *p = ::operator new(n);
    printf("%p\n", p);
  });
  run("nothrow", [&] {
    int *p = new (std::nothrow) int[n / 4];
    printf("%d\n", p == nullptr);
  });
  run("vector", [&] {
    std::vector<int> v;
    v.resize(n / 2);
  });
  run("vector2", [&] { std::vector<int> v(n / 2); });
  run("vector3", [&] {
    std::vector<int> v;
    v.reserve(n / 2);
  });
  run("vector4", [&] {
    std::vector<Big> v;
    v.resize(n);
  });
  run("vector5", [&] { std::vector<Big> v(n); });
  run("vector6", [&] {
    std::vector<Big> v;
    v.reserve(n);
  });
  run("string", [&] {
    std::string v;
    v.resize(n);
  });
  run("string2", [&] { std::string v(n, 'a'); });
  run("string3", [&] {
    std::string v;
    v.reserve(n);
  });
  run("alloc", [&] {
    std::allocator<int> a;
    a.allocate(n / 2);
  });
  run("nothrow2", [&] {
    Big *p = new (std::nothrow) Big[n / (size_t(1) << 58)];
    printf("%d\n", p == nullptr);
    delete[] p;
  });
  run("malloc", [&] {
    void *p = malloc(n);
    printf("%d\n", p == nullptr);
  });
}
