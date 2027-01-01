// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A vector that keeps its first elements in itself, in classes with and without
// virtual functions.
#include <cstdio>
#include <cstdlib>
#include <new>
#include <string>
#include <utility>
template <typename T, size_t N> class Buf {
public:
  T *data() { return reinterpret_cast<T *>(chars); }

private:
  alignas(T) char chars[sizeof(T) * N];
};
template <typename T> class Buf<T, 0> {
public:
  T *data() { return nullptr; }
};
template <typename T, size_t N = 8> class SV {
public:
  SV() {
    ptr = st.data();
    cap = N;
  }
  SV(SV &&o) : SV() { *this = std::move(o); }
  SV &operator=(SV &&o) {
    clear();
    if (o.ptr != o.st.data()) {
      if (ptr != st.data())
        free(ptr);
      ptr = o.ptr;
      size = o.size;
      cap = o.cap;
      o.ptr = nullptr;
      o.size = o.cap = 0;
    } else {
      reserve(o.size);
      for (size_t i = 0; i < o.size; i++) {
        new (&ptr[i]) T(std::move(o.ptr[i]));
        o.ptr[i].~T();
      }
      size = o.size;
      o.size = 0;
    }
    return *this;
  }
  ~SV() {
    clear();
    if (ptr != st.data())
      free(ptr);
  }
  void clear() {
    for (size_t i = 0; i < size; i++)
      ptr[i].~T();
    size = 0;
  }
  void reserve(size_t n) {
    if (n > cap) {
      size_t t = cap ? cap : 1;
      if (t < N)
        t = N;
      while (t < n)
        t <<= 1;
      T *nb = t > N ? static_cast<T *>(malloc(t * sizeof(T))) : st.data();
      if (nb != ptr)
        for (size_t i = 0; i < size; i++) {
          new (&nb[i]) T(std::move(ptr[i]));
          ptr[i].~T();
        }
      if (ptr != st.data())
        free(ptr);
      ptr = nb;
      cap = t;
    }
  }
  void push_back(const T &t) {
    reserve(size + 1);
    new (&ptr[size]) T(t);
    size++;
  }
  void push_back(T &&t) {
    reserve(size + 1);
    new (&ptr[size]) T(std::move(t));
    size++;
  }
  T *begin() { return ptr; }
  T *end() { return ptr + size; }
  size_t count() const { return size; }

private:
  T *ptr = nullptr;
  size_t size = 0;
  size_t cap = 0;
  Buf<T, N> st;
};
struct IR {
  int a = 1;
  SV<std::string> ext;
  SV<unsigned, 4> nums;
  SV<std::pair<std::string, int>, 2> pairs;
};
class Parser {
public:
  void parse(const char *s) {
    std::string e = s;
    ir.nums.push_back(3);
    ir.ext.push_back(std::move(e));
    ir.ext.push_back("lit");
    ir.pairs.push_back({s, 4});
  }
  IR &get() { return ir; }

private:
  IR ir;
};
struct Compiler {
  IR ir;
  explicit Compiler(IR &&i) : ir(std::move(i)) {}
  virtual ~Compiler() = default;
};
struct GL : Compiler {
  SV<std::string> more;
  explicit GL(IR &&i) : Compiler(std::move(i)) { more.push_back("m"); }
};
int main() {
  Parser p;
  for (int i = 0; i < 5; ++i)
    p.parse("first");
  for (auto &e : p.get().ext)
    std::printf("%s ", e.c_str());
  std::puts("");
  GL *g = new GL(std::move(p.get()));
  g->ir.ext.push_back("x");
  for (auto &e : g->ir.ext)
    std::printf("%s ", e.c_str());
  for (auto &e : g->ir.pairs)
    std::printf("%s%d ", e.first.c_str(), e.second);
  std::printf("%zu %zu %s\n", p.get().ext.count(), g->ir.nums.count(),
              g->more.begin()->c_str());
  delete g;
  Parser q;
  q.parse("only");
  Compiler c(std::move(q.get()));
  for (auto &e : c.ir.ext)
    std::printf("%s ", e.c_str());
  std::puts("");
}
