// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
template <typename K> class List {
public:
  class Iter {
  public:
    explicit Iter(const List *l);
    int n() const { return n_; }

  private:
    const List *list_;
    int n_;
  };
};
template <typename K> List<K>::Iter::Iter(const List *l) : list_(l), n_(3) {}
template <typename K> class Simple {
public:
  Simple();
  class Iter {
  public:
    explicit Iter(int l);
    int n_;
  };
  int a;
};
template <typename K> Simple<K>::Simple() : a(2) {}
template <typename K> Simple<K>::Iter::Iter(int l) : n_(l) {}
template <typename K> struct Box {
  explicit Box(K k);
  template <typename U> Box(U u, int n);
  ~Box();
  K k;
};
template <typename K> Box<K>::Box(K k) : k(k) {}
template <typename K>
template <typename U>
Box<K>::Box(U u, int n) : k(K(u) + n) {}
template <typename K> Box<K>::~Box() { std::printf("~%d\n", int(k)); }
int main() {
  Box<int> b(1), c(2.5, 3);
  List<int> l;
  List<int>::Iter it(&l);
  Simple<int> s;
  Simple<int>::Iter i(4);
  std::printf("%d %d %d\n", it.n(), s.a, i.n_);
}
