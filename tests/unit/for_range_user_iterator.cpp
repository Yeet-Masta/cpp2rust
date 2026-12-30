// ADDITIONAL_COMPILE_FLAGS: -std=c++20
#include <cstdio>
template <class V, bool C> struct I {
  typedef V value_type;
  const V *p;
  const V &operator*() const { return *p; }
  I &operator++() {
    ++p;
    return *this;
  }
};
template <class V, bool C, bool D>
bool operator==(const I<V, C> &a, const I<V, D> &b) {
  return a.p == b.p;
}
struct R {
  int a[3];
  I<int, true> begin() const { return {a}; }
  I<int, true> end() const { return {a + 3}; }
};
int main() {
  R r{{1, 2, 3}};
  for (int x : r)
    printf("%d ", x);
  I<int, false> i{r.a};
  printf("%d %d %d\n", (int)(i != r.end()), (int)(i == r.begin()),
         (int)(r.begin() != r.begin()));
  return 0;
}
