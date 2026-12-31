// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#define FIRST p.first
struct Q {
  std::pair<int, int> p{7, 8};
  int f() { return FIRST; }
};
#include <utility>
#include <vector>
namespace N {
template <class T> struct Bz {
  std::vector<T> v{1, 2, 3};
  std::size_t low(const T &k) const { return k > 5 ? 1 : 2; }
};
#define ACC(X)                                                                 \
  T &operator[](const T &k) { return this->v[tr(k).first]; }                   \
  template <class K>                                                           \
    requires requires { typename K::zz; }                                      \
  T &operator[](K &&k) {                                                       \
    return this->v[tr(std::forward<K>(k)).first];                              \
  }                                                                            \
                                                                               \
private:                                                                       \
  template <class K, class... A>                                               \
  std::pair<std::size_t, bool> tr(K &&k, A &&...) {                            \
    std::size_t position = this->low(k);                                       \
    if (position < 2)                                                          \
      return std::pair<std::size_t, bool>(position, false);                    \
    return std::pair<std::size_t, bool>(position, true);                       \
  }                                                                            \
                                                                               \
public:
template <class T> struct Mz : Bz<T> {
  ACC(1)
};
} // namespace N
int main() {
  N::Mz<int> m;
  Q q;
  std::cout << q.f() << q.FIRST;
  std::cout << m[3] << m[9] << '\n';
}
