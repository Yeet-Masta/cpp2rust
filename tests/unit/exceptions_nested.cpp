// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <exception>
#include <functional>
#include <ios>
#include <memory>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>
struct Plain {
  int code;
};
void print(const std::exception &e, int level = 0) {
  printf("%*s%s\n", level, "", e.what());
  try {
    std::rethrow_if_nested(e);
  } catch (const std::exception &n) {
    print(n, level + 1);
  } catch (...) {
    printf("other\n");
  }
}
void open(const std::string &name) {
  try {
    throw std::runtime_error("cannot open " + name);
  } catch (...) {
    std::throw_with_nested(std::logic_error("open failed"));
  }
}
struct Transaction {
  int before = std::uncaught_exceptions();
  ~Transaction() {
    printf(std::uncaught_exceptions() > before ? "rollback\n" : "commit\n");
  }
};
class Resource {
public:
  explicit Resource(std::string n) : name(std::move(n)) {
    printf("+%s\n", name.c_str());
  }
  ~Resource() { printf("-%s\n", name.c_str()); }
  std::string name;
};
struct Holder {
  Resource a;
  std::unique_ptr<Resource> b;
  std::vector<Resource> v;
  Holder() : a("a"), b(new Resource("b")) {
    v.reserve(2);
    v.emplace_back("v0");
    throw Plain{3};
  }
};
template <class T> T checked_div(T a, T b) {
  if (b == 0)
    throw std::domain_error("division by zero");
  return a / b;
}
int depth(int n) {
  Resource r("r" + std::to_string(n));
  if (n == 0)
    throw n;
  try {
    return depth(n - 1);
  } catch (int &e) {
    e += n;
    throw;
  }
}
int seven() { return 7; }
int main() {
  try {
    open("file");
  } catch (const std::exception &e) {
    print(e);
  }
  try {
    std::throw_with_nested(Plain{1});
  } catch (const Plain &p) {
    printf("plain %d\n", p.code);
  }
  try {
    Transaction t;
    throw 1;
  } catch (int) {
  }
  {
    Transaction t;
  }
  try {
    Holder h;
  } catch (Plain p) {
    printf("plain %d\n", p.code);
  }
  try {
    printf("%d\n", checked_div(7, 2));
    printf("%g\n", checked_div(1.0, 0.0));
  } catch (std::logic_error &e) {
    printf("%s\n", e.what());
  }
  try {
    depth(3);
  } catch (int n) {
    printf("sum %d\n", n);
  }
  std::exception_ptr a = std::make_exception_ptr(std::runtime_error("x")),
                     b = a;
  printf("%d %d\n", a == b, a != nullptr);
  b = nullptr;
  printf("%d\n", !b);
  try {
    try {
      throw std::string("one");
    } catch (std::string &s) {
      s += "two";
      throw;
    }
  } catch (const std::string &s) {
    printf("%s\n", s.c_str());
  }
  int arr[2] = {1, 2};
  try {
    throw arr;
  } catch (int *p) {
    printf("%d\n", p[1]);
  }
  try {
    throw seven;
  } catch (int (*f)()) {
    printf("%d\n", f == seven);
  }
  try {
    throw nullptr;
  } catch (std::nullptr_t p) {
    printf("null %d\n", p == nullptr);
  }
  struct Base1 {
    int a = 1;
  };
  struct Base2 {
    int b = 2;
  };
  struct Both : Base1, private Base2 {};
  try {
    try {
      throw Both();
    } catch (Base2 &) {
      printf("private\n");
    }
  } catch (Base1 &x) {
    printf("base1 %d\n", x.a);
  }
  enum class E { A = 4 };
  try {
    throw E::A;
  } catch (int) {
    printf("int\n");
  } catch (E e) {
    printf("enum %d\n", static_cast<int>(e));
  }
  auto f = []() -> std::unique_ptr<Resource> {
    auto p = std::make_unique<Resource>("moved");
    if (p->name.size() > 3)
      throw std::move(p);
    return p;
  };
  try {
    f();
  } catch (std::unique_ptr<Resource> &p) {
    printf("got %s\n", p->name.c_str());
  }
  for (int i = 0; i < 3; ++i)
    switch (i) {
    case 0:
      try {
        throw i;
      } catch (int) {
        printf("sw\n");
        break;
      }
    case 1:
      printf("one\n");
      try {
        continue;
      } catch (...) {
      }
    default:
      printf("d\n");
    }
}
