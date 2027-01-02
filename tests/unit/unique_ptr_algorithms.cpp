// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects that can only be moved in containers and algorithms.
#include <algorithm>
#include <cstdio>
#include <deque>
#include <list>
#include <map>
#include <memory>
#include <numeric>
#include <optional>
#include <queue>
#include <string>
#include <vector>
// unique_ptr elements in containers and algorithms
using P = std::unique_ptr<int>;
struct Shape {
  virtual ~Shape() { printf("~"); }
  virtual int area() const = 0;
};
struct Sq : Shape {
  int s;
  Sq(int s) : s(s) {}
  int area() const override { return s * s; }
};
struct Rect : Shape {
  int a, b;
  Rect(int a, int b) : a(a), b(b) {}
  int area() const override { return a * b; }
};
template <class C> void show(const C &c) {
  for (auto &p : c)
    printf("%d ", p ? *p : -1);
  printf("\n");
}
int main() {
  std::vector<P> v;
  for (int i : {5, 3, 3, 8, 1, 8, 2})
    v.push_back(std::make_unique<int>(i));
  auto less = [](const P &a, const P &b) { return *a < *b; };
  std::sort(v.begin(), v.end(), less);
  show(v);
  v.erase(std::unique(v.begin(), v.end(),
                      [](const P &a, const P &b) { return *a == *b; }),
          v.end());
  show(v);
  v.erase(
      std::remove_if(v.begin(), v.end(), [](const P &p) { return *p == 3; }),
      v.end());
  show(v);
  std::rotate(v.begin(), v.begin() + 1, v.end());
  show(v);
  std::make_heap(v.begin(), v.end(), less);
  std::pop_heap(v.begin(), v.end(), less);
  printf("%d\n", *v.back());
  v.insert(v.begin() + 1, std::make_unique<int>(42));
  show(v);
  std::deque<P> d(std::make_move_iterator(v.begin()),
                  std::make_move_iterator(v.end()));
  show(d);
  show(v);
  std::list<P> l;
  std::move(d.begin(), d.end(), std::back_inserter(l));
  l.sort(less);
  show(l);
  std::map<std::string, P> m;
  m["a"] = std::move(l.front());
  m.emplace("b", nullptr);
  m.try_emplace("c", new int(7));
  m.insert_or_assign("b", std::make_unique<int>(9));
  for (auto &[k, p] : m)
    printf("%s=%d ", k.c_str(), *p);
  printf("\n");
  auto node = m.extract("a");
  node.key() = "z";
  m.insert(std::move(node));
  printf("%d %zu\n", *m.at("z"), m.size());
  std::vector<std::unique_ptr<Shape>> shapes;
  shapes.emplace_back(new Sq(3));
  shapes.push_back(std::make_unique<Rect>(2, 5));
  shapes.emplace_back(new Sq(1));
  std::stable_sort(shapes.begin(), shapes.end(),
                   [](auto &a, auto &b) { return a->area() < b->area(); });
  printf("%d\n",
         std::accumulate(shapes.begin(), shapes.end(), 0,
                         [](int n, auto &s) { return n * 10 + s->area(); }));
  auto it = std::partition(shapes.begin(), shapes.end(),
                           [](auto &s) { return s->area() > 5; });
  shapes.erase(it, shapes.end());
  printf(" %zu\n", shapes.size());
  auto cmp = [](const P &a, const P &b) { return *a > *b; };
  std::priority_queue<P, std::vector<P>, decltype(cmp)> q(cmp);
  q.push(std::make_unique<int>(4));
  q.push(std::make_unique<int>(2));
  printf("%d\n", *q.top());
  std::optional<P> o = std::make_unique<int>(6);
  P taken = std::move(*o);
  printf("%d %d\n", *taken, o->get() == nullptr);
  std::vector<std::vector<P>> nested(2);
  nested[0].push_back(std::move(taken));
  nested.resize(10);
  printf("%d\n", *nested[0][0]);
}
