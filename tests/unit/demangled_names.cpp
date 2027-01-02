// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Names that abi::__cxa_demangle gives.
#include <cstdio>
#include <cstdlib>
#include <cxxabi.h>
#include <memory>
#include <stdexcept>
#include <string>
#include <typeinfo>
#include <vector>
namespace app {
template <class T> struct Widget {
  virtual ~Widget() {}
};
} // namespace app
std::string demangle(const char *name) {
  int status = -4;
  std::unique_ptr<char, void (*)(void *)> res{
      abi::__cxa_demangle(name, nullptr, nullptr, &status), std::free};
  return status == 0 ? res.get() : name;
}
int main() {
  printf("%s\n", demangle(typeid(int).name()).c_str());
  printf("%s\n", demangle(typeid(app::Widget<unsigned>).name()).c_str());
  printf(
      "%s\n",
      demangle(typeid(app::Widget<app::Widget<const char *>>).name()).c_str());
  printf("%s\n", demangle(typeid(std::runtime_error).name()).c_str());
  printf("%s\n", demangle("_ZN3app6WidgetIjED1Ev").c_str());
  printf("%s\n", demangle("_Z3fooiPKcRSt6vectorIiSaIiEE").c_str());
  printf("%s\n", demangle("not mangled").c_str());
  int status;
  abi::__cxa_demangle("?", nullptr, nullptr, &status);
  printf("%d\n", status);
  size_t n = 4;
  char *buf = static_cast<char *>(malloc(n));
  buf = abi::__cxa_demangle("_ZNKSt3mapIiSsE4findERKi", buf, &n, &status);
  printf("%s %d\n", buf, status);
  free(buf);
  try {
    throw std::out_of_range("x");
  } catch (...) {
    printf("%s\n",
           demangle(abi::__cxa_current_exception_type()->name()).c_str());
  }
}
