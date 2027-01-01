// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Allocations that are too large throw std::bad_alloc.
#include <cstdio>
#include <cstdlib>
#include <new>
#include <stdexcept>
#include <string>
#include <vector>

struct Object {
  int value;
  Object() : value(3) {}
  ~Object() {}
};

static int calls;

static void handler() {
  if (++calls == 2) {
    std::set_new_handler(nullptr);
  }
}

static size_t parse(const char *text) {
  return std::strtoull(text, nullptr, 0);
}

template <class F> static void run(const char *name, F f) {
  try {
    f();
    printf("%s: ok\n", name);
  } catch (const std::bad_alloc &) {
    printf("%s: bad_alloc\n", name);
  } catch (const std::length_error &e) {
    printf("%s: %s\n", name, e.what());
  }
}

int main() {
  const char *texts[] = {"3", "-1", "0x1000000000000000"};
  for (const char *text : texts) {
    size_t n = parse(text);
    run("chars", [&] { delete[] new char[n]; });
    run("objects", [&] {
      Object *p = new Object[n];
      printf("%d\n", p[1].value);
      delete[] p;
    });
    run("operator", [&] { ::operator delete(::operator new(n)); });
    run("vector", [&] { std::vector<long>(n).size(); });
    run("insert", [&] {
      std::vector<long> v(1);
      v.insert(v.begin(), n, 2);
      v.resize(n);
      printf("%zu\n", v.size());
    });
  }
  run("string", [] { std::string(parse("-1"), 'x').size(); });
  run("resize", [] {
    std::string s;
    s.resize(parse("-1"), 'x');
  });
  printf("%d\n", ::operator new(parse("-1"), std::nothrow) == nullptr);
  std::set_new_handler(handler);
  run("handler", [] { ::operator delete(::operator new(parse("-1"))); });
  printf("%d\n", calls);
}
