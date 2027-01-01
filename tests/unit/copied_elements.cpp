// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Copies of elements that have a string, through a pointer in a struct.
#include <cstdio>
#include <cstdlib>
#include <new>
#include <string>
struct Id {
  unsigned v;
  Id() : v(0) {}
  Id(unsigned x) : v(x) {}
};
struct Res {
  Id id;
  std::string name;
};
template <typename T> struct Vec {
  T *ptr = nullptr;
  size_t size = 0;
  Vec() = default;
  Vec(const Vec &o) : Vec() { *this = o; }
  Vec &operator=(const Vec &o) {
    if (this == &o)
      return *this;
    ptr = static_cast<T *>(malloc(o.size * sizeof(T)));
    for (size_t i = 0; i < o.size; i++)
      new (&ptr[i]) T(o.ptr[i]);
    size = o.size;
    return *this;
  }
  void make(size_t n) {
    ptr = static_cast<T *>(malloc(n * sizeof(T)));
    for (size_t i = 0; i < n; ++i)
      new (&ptr[i]) T();
    size = n;
  }
  ~Vec() {
    for (size_t i = 0; i < size; i++)
      ptr[i].~T();
    free(ptr);
  }
};
struct Slice {
  Res *ptr;
};
template <typename T> struct Copier {
  T *ptr;
  T *copy(const Copier &o, int i) { return new T(o.ptr[i]); }
  T *copy2(T *p) { return new T(*p); }
};
Res *c1(const Slice &o, int i) { return new Res(o.ptr[i]); }
int main() {
  {
    Res r[2];
    r[1].name = "q";
    Slice v{r};
    Copier<Res> t{r};
    Res *a = c1(v, 1);
    Res *b = t.copy(t, 1), *c = t.copy2(r + 1);
    std::printf("%s%s%s\n", a->name.c_str(), b->name.c_str(), c->name.c_str());
    delete a;
    delete b;
    delete c;
  }

  Vec<Res> a;
  a.make(2);
  a.ptr[0].name = "x";
  a.ptr[1].name = "yy";
  a.ptr[1].id.v = 4;
  Vec<Res> b(a);
  b.ptr[0].name += "!";
  std::printf("%s %s %s %u\n", a.ptr[0].name.c_str(), b.ptr[0].name.c_str(),
              b.ptr[1].name.c_str(), b.ptr[1].id.v);
}
