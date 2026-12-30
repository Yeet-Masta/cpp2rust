#include <cstdio>
#include <initializer_list>
#include <string>
#include <vector>
int sum(std::initializer_list<int> l) {
  int s = 0;
  for (int x : l)
    s += x;
  return s;
}
std::vector<int> mk() { return {4, 5}; }
int main() {
  for (int k : {5, 2, 8})
    printf("%d ", k);
  for (const std::string &s : {std::string("a"), std::string("b")})
    printf("%s ", s.c_str());
  for (auto s : {"x", "y"})
    printf("%s ", s);
  for (int x : mk())
    printf("%d ", x);
  auto l = {1, 2, 3};
  for (auto i : l)
    printf("%d ", i);
  printf("%d %d\n", sum({1, 2}), sum(l));
  auto &&r = {7, 8};
  for (int i : r)
    printf("%d ", i);
  const int &m = 3 + 4;
  printf("%d\n", m);
}
