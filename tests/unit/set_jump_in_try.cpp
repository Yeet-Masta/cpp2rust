// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <csetjmp>
#include <csignal>
#include <iostream>
#include <string>
#include <vector>
std::jmp_buf env;
int run(int x) {
  std::string s = "local";
  std::vector<int> v{1, 2};
  const int r = setjmp(env);
  s += '!';
  v.push_back(r);
  if (r < x)
    std::longjmp(env, r + 1);
  std::cout << s << v.size() << r << '\n';
  return r;
}
int main() {
  std::cout << run(3) << '\n';
  try {
    if (setjmp(env) == 0)
      throw 5;
  } catch (int e) {
    std::cout << e << '\n';
  }
}
