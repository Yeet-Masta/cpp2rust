// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
#include <vector>
struct T {
  int id;
  T(int i) : id(i) { std::cout << "+" << id << ' '; }
  ~T() {
    std::cout << "-" << id << ' ';
    id = -1;
  }
};
int f(int n) {
  int i = 0;
  T a(1);
  std::vector<int> v{1, 2};
again:
  T b(2);
  v.push_back(i);
  std::cout << a.id << b.id << v.size() << ' ';
  if (++i < n)
    goto again;
  {
    T c(3);
    if (i < n + 1) {
      i++;
      goto end;
    }
  }
end:
  std::cout << a.id << '\n';
  return v.size();
}
int main() { std::cout << f(3) << '\n'; }
