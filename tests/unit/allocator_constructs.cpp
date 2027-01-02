// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Allocators construct the elements of containers themselves, not their nodes.
#include <cstdio>
#include <forward_list>
#include <iterator>
#include <list>
#include <map>
#include <memory>
#include <set>
#include <string>
#include <typeinfo>
#include <unordered_map>
#include <unordered_set>
#include <utility>
static int made, gone;
template <typename T> struct Counting {
  using value_type = T;
  Counting() = default;
  template <typename U> Counting(const Counting<U> &) {}
  T *allocate(std::size_t n) { return std::allocator<T>().allocate(n); }
  void deallocate(T *p, std::size_t n) { std::allocator<T>().deallocate(p, n); }
  template <typename U, typename... Args> void construct(U *p, Args &&...args) {
    ++made;
    static_assert(sizeof(U) <= 40, "");
    ::new ((void *)p) U(std::forward<Args>(args)...);
  }
  template <typename U> void destroy(U *p) {
    ++gone;
    p->~U();
  }
  template <typename U> bool operator==(const Counting<U> &) const {
    return true;
  }
  template <typename U> bool operator!=(const Counting<U> &) const {
    return false;
  }
};
struct Key {
  int key;
  bool operator<(const Key &r) const { return key < r.key; }
  bool operator==(const Key &r) const { return key == r.key; }
};
struct KeyHash {
  std::size_t operator()(const Key &k) const { return k.key; }
};
struct Z {
  operator std::pair<const Key, int>() const { return {{z}, 0}; }
  int z;
};
template <typename T> struct Own {
  Own() = default;
  template <typename U> Own(const Own<U> &) {}
  using value_type = T;
  T *allocate(std::size_t n) { return std::allocator<T>().allocate(n); }
  void deallocate(T *p, std::size_t n) { std::allocator<T>().deallocate(p, n); }
  template <typename U> void construct(U *p, const Z &z) {
    ::new (p) U{{z.z + 1}, 0};
  }
  template <typename U> bool operator==(const Own<U> &) { return true; }
  template <typename U> bool operator!=(const Own<U> &) { return false; }
};
struct Point {
  int m;
};
static Point point{7};
struct Proxy {
  typedef std::bidirectional_iterator_tag iterator_category;
  typedef Point &reference;
  struct pointer {
    pointer(Point &v) : value(v) {}
    Point &value;
    Point *operator->() const { return &value; }
  };
  typedef std::ptrdiff_t difference_type;
  typedef Point value_type;
  reference operator*() const { return point; }
  pointer operator->() const { return pointer(point); }
  Proxy &operator--() { return *this; }
};
int main() {
  {
    std::map<int, std::string, std::less<int>,
             Counting<std::pair<const int, std::string>>>
        m;
    m[3] = "three";
    m.emplace(4, "four");
    m.insert({5, "five"});
    m.try_emplace(6, 3, 'x');
    for (auto &e : m)
      printf("%d %s ", e.first, e.second.c_str());
    printf("%d %d\n", made, gone);
    std::list<std::string, Counting<std::string>> l{"a", "b"};
    l.emplace_back(3, 'c');
    l.pop_front();
    std::forward_list<int, Counting<int>> f{1, 2, 3};
    f.pop_front();
    printf("%s %d %d %d\n", l.back().c_str(), f.front(), made, gone);
    std::unordered_map<std::string, int, std::hash<std::string>,
                       std::equal_to<std::string>,
                       Counting<std::pair<const std::string, int>>>
        u;
    u["k"] = 4;
    u.emplace("j", 2);
    u.erase("k");
    std::set<std::string, std::less<std::string>, Counting<std::string>> s{
        "q", "p", "q"};
    printf("%zu %d %s %d %d\n", u.size(), u["j"], s.begin()->c_str(), made,
           gone);
  }
  printf("%d\n", made == gone);
  std::map<Key, int, std::less<Key>, Own<std::pair<const Key, int>>> m;
  m.insert(Z{0});
  m.insert(Z{0});
  m.insert(Z{1});
  std::unordered_map<Key, int, KeyHash, std::equal_to<Key>,
                     Own<std::pair<const Key, int>>>
      u;
  u.insert(Z{0});
  u.insert(Z{2});
  printf("%zu %d %zu\n", m.size(), m.begin()->first.key, u.size());
  std::reverse_iterator<Proxy> r;
  printf("%d %d\n", r->m, &r->m == &(*r).m);
  std::map<int, int> n;
  n.emplace(2L, 3);
  n.emplace('\2', 4);
  printf("%zu %d\n", n.size(), n[2]);
}
