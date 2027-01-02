// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Member functions of what an operator returns.
#include <iostream>
#include <sstream>
#include <string>
struct S {
  std::string v;
  ~S() {}
};
struct T : S {
  std::string str() const { return v; }
};
template <class St> St &&add(St &&s, const char *t) {
  s.v += t;
  return std::move(s);
}
int main() {
  int i = 1;
  std::string s =
      (static_cast<std::ostringstream &&>(std::ostringstream() << "i = " << i))
          .str();
  std::cout << s << '\n';
  std::string u = static_cast<T &&>(add(add(T(), "a"), "b")).str();
  std::cout << u << '\n';
  std::wostringstream w;
  std::wstring ws =
      static_cast<std::wostringstream &&>(std::wostringstream() << L"i = " << i)
          .str();
  std::cout << ws.size() << '\n';
}
