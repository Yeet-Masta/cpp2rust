// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <map>
#include <memory>
#include <string>
struct T {
  int v;
  T(int v = 0) : v(v) { printf("T%d ", v); }
  T(const T &o) : v(o.v) { printf("c%d ", v); }
  T(T &&o) : v(o.v) {
    o.v = -1;
    printf("m%d ", v);
  }
  T &operator=(const T &o) {
    v = o.v;
    printf("=%d ", v);
    return *this;
  }
  ~T() { printf("~%d ", v); }
};
bool operator<(const T &a, const T &b) { return a.v < b.v; }
int main() {
  {
    std::map<int, T> m;
    m[1];
    printf("| ");
    m.emplace(2, 20);
    printf("| ");
    m.emplace(2, 21);
    printf("| ");
    m.erase(1);
    printf("| ");
    m.try_emplace(3, 30);
    printf("| ");
    m.try_emplace(3, 31);
    printf("| ");
    m.erase(m.begin());
    printf("| ");
    m.clear();
    printf("| ");
    m[7].v = 7;
    m[8].v = 8;
    std::map<int, T> n(m);
    printf("| ");
    std::map<int, T> o(std::move(n));
    printf("| ");
  }
  printf("\n");
  {
    std::map<T, int> m;
    m[T(1)] = 2;
    printf("| ");
    T k(5);
    m[k] = 1;
    printf("| ");
    m.erase(k);
    printf("| ");
  }
  printf("\n");
  {
    std::map<int, std::shared_ptr<T>> m;
    m[1] = std::make_shared<T>(4);
    m[2] = std::make_shared<T>(5);
    m.erase(1);
    printf("| ");
  }
  printf("\n");
}
