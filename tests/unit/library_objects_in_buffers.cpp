// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Containers and other library objects in memory of their sizes.

#include <cstdio>
#include <functional>
#include <map>
#include <memory>
#include <new>
#include <optional>
#include <string>
#include <vector>
template <class T> struct Raw {
  alignas(T) unsigned char buf[sizeof(T)];
  template <class... A> T &make(A &&...a) {
    return *::new (static_cast<void *>(buf)) T(std::forward<A>(a)...);
  }
  T &get() { return *reinterpret_cast<T *>(buf); }
  ~Raw() { get().~T(); }
};
template <class T> size_t all(const T &v) {
  Raw<T> a, b, c, d;
  a.make();
  b.make(v);
  c.make(std::move(b.get()));
  d.make(c.get());
  a.get() = d.get();
  size_t n = a.get().size() * 100 + c.get().size() * 10 + d.get().size();
  b.get() = std::move(a.get());
  return n + b.get().size() * 1000;
}
template <class T> struct Opt {
  union {
    char dummy;
    T v;
  };
  bool has = false;
  Opt() : dummy(0) {}
  Opt(const T &t) : v(t), has(true) {}
  Opt(const Opt &o) : dummy(0) {
    if (o.has) {
      new (&v) T(o.v);
      has = true;
    }
  }
  ~Opt() {
    if (has)
      v.~T();
  }
};
template <class T, size_t N> struct Static {
  alignas(T) char mem[N * sizeof(T)];
  size_t n = 0;
  template <class... A> void add(A &&...a) {
    new (mem + n++ * sizeof(T)) T(std::forward<A>(a)...);
  }
  T *data() { return reinterpret_cast<T *>(mem); }
  ~Static() {
    while (n)
      data()[--n].~T();
  }
};
int main() {
  std::vector<int> v{1, 2, 3};
  printf("%zu %zu %zu %zu\n", all(v), all(std::string("ab")),
         all(std::vector<std::string>{"x", "y"}),
         all(std::map<int, int>{{1, 2}}));
  Raw<std::vector<int>> r;
  r.make(4, 9);
  printf("%d\n", r.get()[3]);
  {
    Raw<std::vector<int>> q;
    q.make(v.begin(), v.end());
    printf("%d\n", q.get()[2]);
  }
  {
    Raw<std::vector<double>> q;
    q.make(size_t(5));
    q.get().resize(7, 1.5);
    printf("%g %g\n", q.get()[4], q.get()[6]);
  }
  Opt<std::vector<int>> o(v), e, p(o);
  printf("%d %zu\n", e.has, p.v.size());
  Static<std::vector<std::string>, 3> s;
  s.add();
  s.add(2, "q");
  s.add(s.data()[1]);
  s.data()[0].push_back("z");
  printf("%s %s %zu\n", s.data()[0][0].c_str(), s.data()[2][1].c_str(), s.n);
  Raw<std::function<int(int)>> f;
  int k = 2;
  f.make([k](int x) { return x * k; });
  printf("%d\n", f.get()(4));
  Raw<std::shared_ptr<int>> sp;
  sp.make(new int(6));
  auto other = sp.get();
  printf("%d %ld\n", *other, other.use_count());
  Raw<std::optional<std::string>> os;
  os.make("text");
  printf("%s\n", os.get()->c_str());
  auto *m = static_cast<std::vector<int> *>(
      ::operator new(2 * sizeof(std::vector<int>)));
  new (m) std::vector<int>();
  new (m + 1) std::vector<int>(m[0]);
  m[1].push_back(4);
  printf("%zu %zu\n", m[0].size(), m[1].size());
  m[0].~vector();
  m[1].~vector();
  ::operator delete(m);
}
